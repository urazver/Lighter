use super::LightDriver;
use crate::models::DiscoveredDevice;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};
use windows::core::{s, PCSTR, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Threading::{CreateMutexA, ReleaseMutex, WaitForSingleObject};

type FnIsOpen = unsafe extern "stdcall" fn() -> u32;
type FnInp32 = unsafe extern "stdcall" fn(u16) -> u8;
type FnOut32 = unsafe extern "stdcall" fn(u16, u8);

struct InpOutApi {
    is_open: FnIsOpen,
    inp32: FnInp32,
    out32: FnOut32,
}

static INPOUT: OnceLock<Option<InpOutApi>> = OnceLock::new();

fn candidate_dll_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            paths.push(dir.join("resources").join("inpoutx64.dll"));
            paths.push(dir.join("inpoutx64.dll"));
        }
    }
    paths.push(PathBuf::from("resources\\inpoutx64.dll"));
    paths.push(PathBuf::from("inpoutx64.dll"));
    paths
}

fn get_inpout() -> Option<&'static InpOutApi> {
    INPOUT
        .get_or_init(|| unsafe {
            for p in candidate_dll_paths() {
                if !p.exists() {
                    continue;
                }
                let wide: Vec<u16> = OsStr::new(&p)
                    .encode_wide()
                    .chain(std::iter::once(0))
                    .collect();
                let Ok(hmod) = LoadLibraryW(PCWSTR(wide.as_ptr())) else {
                    continue;
                };
                let Some(f_open) = GetProcAddress(hmod, PCSTR(s!("IsInpOutDriverOpen").as_ptr()))
                else {
                    continue;
                };
                let Some(f_inp) = GetProcAddress(hmod, PCSTR(s!("Inp32").as_ptr())) else {
                    continue;
                };
                let Some(f_out) = GetProcAddress(hmod, PCSTR(s!("Out32").as_ptr())) else {
                    continue;
                };
                let api = InpOutApi {
                    is_open: std::mem::transmute(f_open),
                    inp32: std::mem::transmute(f_inp),
                    out32: std::mem::transmute(f_out),
                };
                if (api.is_open)() == 1 {
                    return Some(api);
                }
            }
            None
        })
        .as_ref()
}

struct SmbusMutex(HANDLE);

impl SmbusMutex {
    fn lock() -> Option<Self> {
        unsafe {
            let h = CreateMutexA(None, false, s!("Global\\Access_SMBUS.HTP.Method")).ok()?;
            let res = WaitForSingleObject(h, 150);
            if res == WAIT_OBJECT_0 {
                Some(Self(h))
            } else {
                let _ = CloseHandle(h);
                None
            }
        }
    }
}

impl Drop for SmbusMutex {
    fn drop(&mut self) {
        unsafe {
            let _ = ReleaseMutex(self.0);
            let _ = CloseHandle(self.0);
        }
    }
}

unsafe fn smbus_read_byte(api: &InpOutApi, base: u16, addr7: u8, reg: u8) -> Option<u8> {
    unsafe {
        (api.out32)(base, 0x1E);
        for _ in 0..40 {
            if ((api.inp32)(base) & 0x01) == 0 {
                break;
            }
            thread::sleep(Duration::from_micros(250));
        }
        (api.out32)(base + 4, (addr7 << 1) | 1);
        (api.out32)(base + 3, reg);
        (api.out32)(base + 2, 0x48);
        for _ in 0..80 {
            let st = (api.inp32)(base);
            if (st & 0x01) == 0 && (st & 0x1E) != 0 {
                break;
            }
            thread::sleep(Duration::from_micros(250));
        }
        let st = (api.inp32)(base);
        (api.out32)(base, st);
        if (st & 0x04) != 0 {
            return None;
        }
        if (st & 0x02) != 0 {
            Some((api.inp32)(base + 5))
        } else {
            None
        }
    }
}

unsafe fn smbus_write_byte(api: &InpOutApi, base: u16, addr7: u8, reg: u8, val: u8) -> bool {
    unsafe {
        (api.out32)(base, 0x1E);
        for _ in 0..40 {
            if ((api.inp32)(base) & 0x01) == 0 {
                break;
            }
            thread::sleep(Duration::from_micros(250));
        }
        (api.out32)(base + 4, addr7 << 1);
        (api.out32)(base + 3, reg);
        (api.out32)(base + 5, val);
        (api.out32)(base + 2, 0x48);
        for _ in 0..80 {
            let st = (api.inp32)(base);
            if (st & 0x01) == 0 && (st & 0x1E) != 0 {
                break;
            }
            thread::sleep(Duration::from_micros(250));
        }
        let st = (api.inp32)(base);
        (api.out32)(base, st);
        (st & 0x02) != 0
    }
}

pub fn scan_kingston_fury_ddr5() -> Vec<DiscoveredDevice> {
    let Some(api) = get_inpout() else {
        return vec![];
    };
    let Some(_guard) = SmbusMutex::lock() else {
        return vec![];
    };

    let mut out = Vec::new();
    for base in [0x0B00u16, 0x0B20u16] {
        for addr in 0x60u8..=0x67u8 {
            if let Some(sig) = unsafe { smbus_read_byte(api, base, addr, 0x00) } {
                if sig == 0x5A {
                    let slot = out.len() + 1;
                    out.push(DiscoveredDevice {
                        id: format!("fury-ddr5-{:04x}-{:02x}", base, addr),
                        name: format!("Kingston Fury DDR5 #{}", slot),
                        protocol: "kingston_fury_ddr5".to_string(),
                        path: format!("{:04x}:{:02x}", base, addr),
                        vid: None,
                        pid: None,
                        details: format!("SMBus 0x{:04X} · Addr 0x{:02X} · DDR5 RGB", base, addr),
                        led_count_hint: Some(1),
                    });
                }
            }
        }
        if !out.is_empty() {
            break;
        }
    }
    out
}

pub struct KingstonFuryDdr5Driver {
    base: u16,
    addr: u8,
    last_sent: Option<(u8, u8, u8, u8)>,
    last_write_time: Instant,
}

impl KingstonFuryDdr5Driver {
    pub fn open(path: &str) -> Result<Self, String> {
        let _ = get_inpout().ok_or_else(|| "InpOutx64 driver not available".to_string())?;
        let mut parts = path.split(':');
        let base = parts
            .next()
            .and_then(|s| u16::from_str_radix(s, 16).ok())
            .ok_or_else(|| format!("Invalid SMBus base in {}", path))?;
        let addr = parts
            .next()
            .and_then(|s| u8::from_str_radix(s, 16).ok())
            .ok_or_else(|| format!("Invalid SMBus addr in {}", path))?;

        Ok(Self {
            base,
            addr,
            last_sent: None,
            last_write_time: Instant::now() - Duration::from_secs(1),
        })
    }

    fn write_color(&mut self, r: u8, g: u8, b: u8, brightness_pct: u8) -> Result<(), String> {
        let api = get_inpout().ok_or_else(|| "InpOutx64 unavailable".to_string())?;
        let _guard = SmbusMutex::lock().ok_or_else(|| "SMBus mutex busy".to_string())?;

        let br = brightness_pct.min(100);
        let seq = [
            (0x08u8, 0x53u8),
            (0x09, 0x00),
            (0x20, br),
            (0x31, r),
            (0x32, g),
            (0x33, b),
            (0x08, 0x44),
        ];
        unsafe {
            for (reg, val) in seq {
                smbus_write_byte(api, self.base, self.addr, reg, val);
                thread::sleep(Duration::from_micros(600));
            }
        }
        self.last_sent = Some((r, g, b, br));
        self.last_write_time = Instant::now();
        Ok(())
    }
}

impl LightDriver for KingstonFuryDdr5Driver {
    fn send_frame(
        &mut self,
        colors: &[(u8, u8, u8)],
        brightness: u8,
        _max_packets: u8,
    ) -> Result<(), String> {
        if colors.is_empty() {
            return Ok(());
        }
        let (r, g, b) = colors[0];
        let br = brightness.min(100);
        if self.last_sent == Some((r, g, b, br)) {
            return Ok(());
        }
        // Throttle SMBus writes to <= 20 Hz so SPD/telemetry bus stays healthy
        if self.last_write_time.elapsed() < Duration::from_millis(50) {
            return Ok(());
        }
        self.write_color(r, g, b, br)
    }

    fn turn_off(&mut self) -> Result<(), String> {
        self.write_color(0, 0, 0, 0)
    }

    fn test_orange_pulse(&mut self) -> Result<(), String> {
        for br in (0..=100).step_by(12) {
            self.write_color(255, 95, 0, br as u8)?;
            thread::sleep(Duration::from_millis(28));
        }
        thread::sleep(Duration::from_millis(120));
        for br in (0..=100).rev().step_by(12) {
            self.write_color(255, 95, 0, br as u8)?;
            thread::sleep(Duration::from_millis(28));
        }
        self.turn_off()
    }
}
