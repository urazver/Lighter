use crate::models::{AmbientConfig, LedPoint, MonitorInfo, MonitorLayoutItem};
use std::collections::HashMap;
use std::mem::size_of;
use windows::core::Interface;
use windows::Win32::Foundation::{BOOL, LPARAM, RECT};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
    D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAPPED_SUBRESOURCE,
    D3D11_MAP_READ, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter, IDXGIFactory1, IDXGIOutput1, IDXGIOutputDuplication,
    DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO,
};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, EnumDisplayMonitors,
    GetDC, GetDIBits, GetMonitorInfoW, ReleaseDC, SelectObject, SetStretchBltMode, StretchBlt,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HALFTONE, HDC, HMONITOR, MONITORINFOEXW,
    SRCCOPY,
};

const SAMPLE_W: i32 = 80;
const SAMPLE_H: i32 = 45;

unsafe extern "system" fn enum_monitor_proc(
    hmonitor: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    unsafe {
        let list = &mut *(lparam.0 as *mut Vec<MonitorInfo>);
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if GetMonitorInfoW(hmonitor, &mut info as *mut MONITORINFOEXW as *mut _).as_bool() {
            let rc = info.monitorInfo.rcMonitor;
            let is_primary = (info.monitorInfo.dwFlags & 1) != 0;
            let name_len = info
                .szDevice
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(info.szDevice.len());
            let raw_name = String::from_utf16_lossy(&info.szDevice[..name_len]);
            let short_name = raw_name
                .trim_start_matches("\\\\.\\")
                .replace("DISPLAY", "Дисплей ");
            list.push(MonitorInfo {
                id: raw_name,
                name: format!(
                    "{} ({}×{})",
                    short_name,
                    rc.right - rc.left,
                    rc.bottom - rc.top
                ),
                x: rc.left,
                y: rc.top,
                width: rc.right - rc.left,
                height: rc.bottom - rc.top,
                is_primary,
            });
        }
        BOOL(1)
    }
}

pub fn get_monitors() -> Vec<MonitorInfo> {
    let mut list: Vec<MonitorInfo> = Vec::new();
    unsafe {
        let ptr = &mut list as *mut Vec<MonitorInfo> as isize;
        let _ = EnumDisplayMonitors(HDC::default(), None, Some(enum_monitor_proc), LPARAM(ptr));
    }
    list
}

#[derive(Clone)]
pub struct CapturedMonitor {
    pub pixels: Vec<u8>, // BGRA, SAMPLE_W * SAMPLE_H * 4
}

struct DxgiOutputDup {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    duplication: IDXGIOutputDuplication,
    staging: Option<ID3D11Texture2D>,
    width: u32,
    height: u32,
    last_frame: Option<CapturedMonitor>,
}

impl DxgiOutputDup {
    fn create_for_monitor(monitor_id: &str) -> Option<Self> {
        unsafe {
            let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
            let mut adapter_idx = 0;
            while let Ok(adapter) = factory.EnumAdapters1(adapter_idx) {
                adapter_idx += 1;
                let mut out_idx = 0;
                while let Ok(output) = adapter.EnumOutputs(out_idx) {
                    out_idx += 1;
                    let Ok(desc) = output.GetDesc() else { continue };
                    let len = desc
                        .DeviceName
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(desc.DeviceName.len());
                    let dev_name = String::from_utf16_lossy(&desc.DeviceName[..len]);
                    if dev_name.eq_ignore_ascii_case(monitor_id) {
                        let Ok(output1) = output.cast::<IDXGIOutput1>() else { continue };
                        let Ok(base_adapter) = adapter.cast::<IDXGIAdapter>() else { continue };
                        let mut device = None;
                        let mut context = None;
                        let hr = D3D11CreateDevice(
                            &base_adapter,
                            D3D_DRIVER_TYPE_UNKNOWN,
                            None,
                            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                            None,
                            D3D11_SDK_VERSION,
                            Some(&mut device),
                            None,
                            Some(&mut context),
                        );
                        if hr.is_err() {
                            continue;
                        }
                        let device = device?;
                        let context = context?;
                        let duplication = output1.DuplicateOutput(&device).ok()?;
                        let w = (desc.DesktopCoordinates.right - desc.DesktopCoordinates.left).max(1) as u32;
                        let h = (desc.DesktopCoordinates.bottom - desc.DesktopCoordinates.top).max(1) as u32;
                        return Some(Self {
                            device,
                            context,
                            duplication,
                            staging: None,
                            width: w,
                            height: h,
                            last_frame: None,
                        });
                    }
                }
            }
            None
        }
    }

    fn capture(&mut self) -> Result<Option<CapturedMonitor>, bool> {
        unsafe {
            let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut resource = None;
            match self.duplication.AcquireNextFrame(0, &mut info, &mut resource) {
                Ok(()) => {
                    let res = resource.ok_or(false)?;
                    let tex: ID3D11Texture2D = res.cast().map_err(|_| false)?;

                    if self.staging.is_none() {
                        let mut desc = D3D11_TEXTURE2D_DESC::default();
                        tex.GetDesc(&mut desc);
                        desc.Usage = D3D11_USAGE_STAGING;
                        desc.BindFlags = 0;
                        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
                        desc.MiscFlags = 0;
                        self.width = desc.Width;
                        self.height = desc.Height;
                        let mut stg = None;
                        if self.device.CreateTexture2D(&desc, None, Some(&mut stg)).is_ok() {
                            self.staging = stg;
                        }
                    }

                    if let Some(staging) = &self.staging {
                        self.context.CopyResource(staging, &tex);
                        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                        if self
                            .context
                            .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                            .is_ok()
                        {
                            let mut pixels = vec![0u8; (SAMPLE_W * SAMPLE_H * 4) as usize];
                            let pitch = mapped.RowPitch as usize;
                            let base = mapped.pData as *const u8;
                            for sy in 0..SAMPLE_H {
                                let src_y = ((sy as u32 * self.height) / SAMPLE_H as u32) as usize;
                                let row = base.add(src_y * pitch);
                                for sx in 0..SAMPLE_W {
                                    let src_x = ((sx as u32 * self.width) / SAMPLE_W as u32) as usize;
                                    let src_off = src_x * 4;
                                    let dst_off = ((sy * SAMPLE_W + sx) * 4) as usize;
                                    pixels[dst_off] = *row.add(src_off);
                                    pixels[dst_off + 1] = *row.add(src_off + 1);
                                    pixels[dst_off + 2] = *row.add(src_off + 2);
                                    pixels[dst_off + 3] = 255;
                                }
                            }
                            self.context.Unmap(staging, 0);
                            let cap = CapturedMonitor { pixels };
                            self.last_frame = Some(cap.clone());
                            let _ = self.duplication.ReleaseFrame();
                            return Ok(Some(cap));
                        }
                    }
                    let _ = self.duplication.ReleaseFrame();
                    Ok(self.last_frame.clone())
                }
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {
                    // No desktop change since last frame: reuse cached frame in 0ms!
                    Ok(self.last_frame.clone())
                }
                Err(e) if e.code() == DXGI_ERROR_ACCESS_LOST => Err(true),
                Err(_) => Err(false),
            }
        }
    }
}

pub struct ScreenCapturer {
    dxgi: HashMap<String, DxgiOutputDup>,
}

impl ScreenCapturer {
    pub fn new() -> Self {
        Self {
            dxgi: HashMap::new(),
        }
    }

    pub fn capture_monitor(&mut self, mon: &MonitorInfo) -> Option<CapturedMonitor> {
        if !self.dxgi.contains_key(&mon.id) {
            if let Some(dup) = DxgiOutputDup::create_for_monitor(&mon.id) {
                self.dxgi.insert(mon.id.clone(), dup);
            }
        }

        if let Some(dup) = self.dxgi.get_mut(&mon.id) {
            match dup.capture() {
                Ok(Some(cap)) => return Some(cap),
                Ok(None) => {}
                Err(_lost) => {
                    self.dxgi.remove(&mon.id);
                }
            }
        }

        // GDI fallback only when DXGI hasn't produced its first frame yet or access was lost
        capture_monitor_gdi(mon)
    }
}

fn capture_monitor_gdi(mon: &MonitorInfo) -> Option<CapturedMonitor> {
    unsafe {
        let hdc_screen = GetDC(None);
        if hdc_screen.is_invalid() {
            return None;
        }
        let hdc_mem = CreateCompatibleDC(hdc_screen);
        let hbm = CreateCompatibleBitmap(hdc_screen, SAMPLE_W, SAMPLE_H);
        let old = SelectObject(hdc_mem, hbm);

        let _ = SetStretchBltMode(hdc_mem, HALFTONE);
        let ok = StretchBlt(
            hdc_mem,
            0,
            0,
            SAMPLE_W,
            SAMPLE_H,
            hdc_screen,
            mon.x,
            mon.y,
            mon.width,
            mon.height,
            SRCCOPY,
        )
        .as_bool();

        let mut pixels = vec![0u8; (SAMPLE_W * SAMPLE_H * 4) as usize];
        if ok {
            let mut bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: SAMPLE_W,
                    biHeight: -SAMPLE_H,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            GetDIBits(
                hdc_mem,
                hbm,
                0,
                SAMPLE_H as u32,
                Some(pixels.as_mut_ptr() as *mut _),
                &mut bmi,
                DIB_RGB_COLORS,
            );
        }

        SelectObject(hdc_mem, old);
        let _ = DeleteObject(hbm);
        let _ = DeleteDC(hdc_mem);
        ReleaseDC(None, hdc_screen);

        if ok {
            Some(CapturedMonitor { pixels })
        } else {
            None
        }
    }
}

fn detect_black_bar_crop(cap: &CapturedMonitor) -> f32 {
    // Check top & bottom 12% rows for cinema letterbox bars
    let rows = 5i32;
    let mut top_luma = 0u32;
    let mut bot_luma = 0u32;
    let mut cnt = 0u32;
    for y in 0..rows {
        for x in (4..SAMPLE_W - 4).step_by(4) {
            let ti = ((y * SAMPLE_W + x) * 4) as usize;
            let bi = (((SAMPLE_H - 1 - y) * SAMPLE_W + x) * 4) as usize;
            top_luma += cap.pixels[ti] as u32 + cap.pixels[ti + 1] as u32 + cap.pixels[ti + 2] as u32;
            bot_luma += cap.pixels[bi] as u32 + cap.pixels[bi + 1] as u32 + cap.pixels[bi + 2] as u32;
            cnt += 3;
        }
    }
    let avg_top = top_luma as f32 / cnt.max(1) as f32;
    let avg_bot = bot_luma as f32 / cnt.max(1) as f32;
    if avg_top < 14.0 && avg_bot < 14.0 {
        0.14
    } else {
        0.0
    }
}

pub fn sample_leds_for_monitors(
    led_points: &[LedPoint],
    layout: &[MonitorLayoutItem],
    ambient_cfg: &AmbientConfig,
    monitors_info: &[MonitorInfo],
    capturer: &mut ScreenCapturer,
    cache: &mut HashMap<String, CapturedMonitor>,
) -> Vec<(u8, u8, u8)> {
    let active_layout: Vec<&MonitorLayoutItem> = if layout.iter().any(|m| m.enabled) {
        layout.iter().filter(|m| m.enabled).collect()
    } else {
        return vec![(0, 0, 0); led_points.len()];
    };

    for item in &active_layout {
        if !cache.contains_key(&item.monitor_id) {
            if let Some(info) = monitors_info.iter().find(|m| m.id == item.monitor_id) {
                if let Some(cap) = capturer.capture_monitor(info) {
                    cache.insert(item.monitor_id.clone(), cap);
                }
            }
        }
    }

    let depth = (ambient_cfg.zone_depth.clamp(5, 50) as f32) / 100.0;
    let sat = (ambient_cfg.saturation.clamp(50, 200) as f32) / 100.0;
    let floor = (ambient_cfg.ambient_floor.min(25) as f32) * 2.55;
    let wb_r = (ambient_cfg.white_balance_r.clamp(50, 100) as f32) / 100.0;
    let wb_g = (ambient_cfg.white_balance_g.clamp(50, 100) as f32) / 100.0;
    let wb_b = (ambient_cfg.white_balance_b.clamp(50, 100) as f32) / 100.0;

    let mut crops: HashMap<String, f32> = HashMap::new();
    if ambient_cfg.black_bar_removal {
        for (id, cap) in cache.iter() {
            crops.insert(id.clone(), detect_black_bar_crop(cap));
        }
    }

    led_points
        .iter()
        .map(|pt| {
            let mut best_mon: Option<&MonitorLayoutItem> = None;
            let mut best_dist = f32::MAX;
            for m in &active_layout {
                let cx = pt.x.clamp(m.x, m.x + m.width);
                let cy = pt.y.clamp(m.y, m.y + m.height);
                let dx = pt.x - cx;
                let dy = pt.y - cy;
                let d = dx * dx + dy * dy;
                if d < best_dist {
                    best_dist = d;
                    best_mon = Some(m);
                }
            }

            let Some(mon) = best_mon else {
                return (0, 0, 0);
            };
            let Some(cap) = cache.get(&mon.monitor_id) else {
                return (0, 0, 0);
            };

            let nx = ((pt.x - mon.x) / mon.width.max(0.01)).clamp(0.0, 1.0);
            let ny = ((pt.y - mon.y) / mon.height.max(0.01)).clamp(0.0, 1.0);
            let crop_y = crops.get(&mon.monitor_id).copied().unwrap_or(0.0);

            let sx = if nx < 0.15 {
                depth * 0.5
            } else if nx > 0.85 {
                1.0 - depth * 0.5
            } else {
                nx
            };
            let raw_sy = if ny < 0.15 {
                depth * 0.5
            } else if ny > 0.85 {
                1.0 - depth * 0.5
            } else {
                ny
            };
            let sy = (crop_y + raw_sy * (1.0 - 2.0 * crop_y)).clamp(0.0, 1.0);

            let px = (sx * (SAMPLE_W - 1) as f32).round() as i32;
            let py = (sy * (SAMPLE_H - 1) as f32).round() as i32;

            let mut r_sum = 0u32;
            let mut g_sum = 0u32;
            let mut b_sum = 0u32;
            let mut cnt = 0u32;
            for oy in -2..=2 {
                for ox in -2..=2 {
                    let x = (px + ox).clamp(0, SAMPLE_W - 1);
                    let y = (py + oy).clamp(0, SAMPLE_H - 1);
                    let idx = ((y * SAMPLE_W + x) * 4) as usize;
                    b_sum += cap.pixels[idx] as u32;
                    g_sum += cap.pixels[idx + 1] as u32;
                    r_sum += cap.pixels[idx + 2] as u32;
                    cnt += 1;
                }
            }

            let mut r = r_sum as f32 / cnt as f32;
            let mut g = g_sum as f32 / cnt as f32;
            let mut b = b_sum as f32 / cnt as f32;

            if (sat - 1.0).abs() > 0.01 {
                let gray = 0.299 * r + 0.587 * g + 0.114 * b;
                r = (gray + (r - gray) * sat).clamp(0.0, 255.0);
                g = (gray + (g - gray) * sat).clamp(0.0, 255.0);
                b = (gray + (b - gray) * sat).clamp(0.0, 255.0);
            }

            // Ambient floor + white balance
            r = (r.max(floor) * wb_r).clamp(0.0, 255.0);
            g = (g.max(floor) * wb_g).clamp(0.0, 255.0);
            b = (b.max(floor) * wb_b).clamp(0.0, 255.0);

            (r as u8, g as u8, b as u8)
        })
        .collect()
}
