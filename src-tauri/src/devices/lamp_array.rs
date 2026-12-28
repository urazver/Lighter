use super::LightDriver;
use crate::models::DiscoveredDevice;
use hidapi::{HidApi, HidDevice};
use std::ffi::CString;
use std::thread;
use std::time::Duration;

const USAGE_PAGE_LAMP_ARRAY: u16 = 0x0059;
const REPORT_ATTRIBUTES: u8 = 1;
const REPORT_MULTI_UPDATE: u8 = 4;
const REPORT_RANGE_UPDATE: u8 = 5;
const REPORT_CONTROL: u8 = 6;

fn read_attributes(dev: &HidDevice) -> Option<(usize, usize)> {
    let mut buf = [0u8; 128];
    buf[0] = REPORT_ATTRIBUTES;
    let len = dev.get_feature_report(&mut buf).ok()?;
    if len < 3 {
        return None;
    }
    let lamp_count = u16::from_le_bytes([buf[1], buf[2]]) as usize;
    Some((lamp_count.max(1), len))
}

pub fn scan_lamp_array_devices() -> Vec<DiscoveredDevice> {
    let Ok(api) = HidApi::new() else {
        return vec![];
    };
    let mut results = Vec::new();
    for info in api.device_list() {
        if info.usage_page() != USAGE_PAGE_LAMP_ARRAY {
            continue;
        }
        let Ok(dev) = info.open_device(&api) else {
            continue;
        };
        let Some((lamp_count, _feat_len)) = read_attributes(&dev) else {
            continue;
        };
        let vid = info.vendor_id();
        let pid = info.product_id();
        let product = info
            .product_string()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                if vid == 0x048D && pid == 0x5711 {
                    "Gigabyte RGB Fusion / Motherboard".to_string()
                } else {
                    format!("Dynamic Lighting {:04X}:{:04X}", vid, pid)
                }
            });
        let path = info.path().to_string_lossy().to_string();
        results.push(DiscoveredDevice {
            id: format!("lamparray-{:04x}-{:04x}-{}", vid, pid, results.len()),
            name: format!("{} (Dynamic Lighting)", product),
            protocol: "lamp_array".to_string(),
            path,
            vid: Some(vid),
            pid: Some(pid),
            details: format!(
                "HID LampArray · VID:{:04X} PID:{:04X} · {} LEDs",
                vid, pid, lamp_count
            ),
            led_count_hint: Some(lamp_count),
        });
    }
    results
}

pub struct LampArrayDriver {
    device: HidDevice,
    lamp_count: usize,
    feat_len: usize,
}

impl LampArrayDriver {
    pub fn open(path: &str) -> Result<Self, String> {
        let api = HidApi::new().map_err(|e| format!("HidApi error: {}", e))?;
        let c_path = CString::new(path).map_err(|e| format!("Invalid path: {}", e))?;
        let device = api
            .open_path(&c_path)
            .map_err(|e| format!("Failed to open LampArray HID: {}", e))?;

        let (lamp_count, feat_len) =
            read_attributes(&device).ok_or_else(|| "Failed to read LampArray attributes".to_string())?;

        // Take over control from autonomous firmware mode
        let mut ctrl = vec![0u8; feat_len.max(2)];
        ctrl[0] = REPORT_CONTROL;
        ctrl[1] = 0; // AutonomousMode = false
        let _ = device.send_feature_report(&ctrl);

        Ok(Self {
            device,
            lamp_count,
            feat_len,
        })
    }

    fn send_range(&mut self, start: u16, end: u16, r: u8, g: u8, b: u8, intensity: u8) -> Result<(), String> {
        let mut buf = vec![0u8; self.feat_len.max(10)];
        buf[0] = REPORT_RANGE_UPDATE;
        buf[1] = 1; // Complete
        buf[2..4].copy_from_slice(&start.to_le_bytes());
        buf[4..6].copy_from_slice(&end.to_le_bytes());
        buf[6] = r;
        buf[7] = g;
        buf[8] = b;
        buf[9] = intensity;
        self.device
            .send_feature_report(&buf)
            .map_err(|e| format!("LampArray range error: {}", e))
    }
}

impl LightDriver for LampArrayDriver {
    fn send_frame(
        &mut self,
        colors: &[(u8, u8, u8)],
        brightness: u8,
        _max_packets: u8,
    ) -> Result<(), String> {
        if colors.is_empty() {
            return Ok(());
        }
        let intensity = ((brightness.min(100) as u16 * 255) / 100) as u8;
        let first = colors[0];
        if self.lamp_count == 1 || colors.iter().all(|&c| c == first) {
            return self.send_range(
                0,
                (self.lamp_count.saturating_sub(1)) as u16,
                first.0,
                first.1,
                first.2,
                intensity,
            );
        }

        // Multi-LED update in chunks of up to 8 lamps per report
        let n = self.lamp_count;
        let mut offset = 0usize;
        while offset < n {
            let chunk_len = (n - offset).min(8);
            let is_last = offset + chunk_len >= n;
            let mut buf = vec![0u8; self.feat_len.max(51)];
            buf[0] = REPORT_MULTI_UPDATE;
            buf[1] = if is_last { 1 } else { 0 };
            buf[2] = chunk_len as u8;
            for j in 0..chunk_len {
                let lamp_id = (offset + j) as u16;
                let id_off = 3 + j * 2;
                buf[id_off..id_off + 2].copy_from_slice(&lamp_id.to_le_bytes());

                let src_idx = ((offset + j) * colors.len()) / n;
                let (r, g, b) = colors[src_idx];
                let col_off = 19 + j * 4;
                buf[col_off] = r;
                buf[col_off + 1] = g;
                buf[col_off + 2] = b;
                buf[col_off + 3] = intensity;
            }
            self.device
                .send_feature_report(&buf)
                .map_err(|e| format!("LampArray multi error: {}", e))?;
            offset += chunk_len;
        }
        Ok(())
    }

    fn turn_off(&mut self) -> Result<(), String> {
        self.send_range(0, (self.lamp_count.saturating_sub(1)) as u16, 0, 0, 0, 0)
    }

    fn test_orange_pulse(&mut self) -> Result<(), String> {
        let end = (self.lamp_count.saturating_sub(1)) as u16;
        for step in (0..=255).step_by(18) {
            self.send_range(0, end, 255, 95, 0, step as u8)?;
            thread::sleep(Duration::from_millis(22));
        }
        thread::sleep(Duration::from_millis(120));
        for step in (0..=255).rev().step_by(18) {
            self.send_range(0, end, 255, 95, 0, step as u8)?;
            thread::sleep(Duration::from_millis(22));
        }
        self.turn_off()
    }
}
