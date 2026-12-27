use super::LightDriver;
use hidapi::{HidApi, HidDevice};
use std::ffi::CString;
use std::thread;
use std::time::Duration;

pub struct RobobloqHidDriver {
    device: HidDevice,
    seq: u8,
    last_brightness: Option<u8>,
    last_groups: Vec<[u8; 5]>,
}

impl RobobloqHidDriver {
    pub fn open(path: &str) -> Result<Self, String> {
        let api = HidApi::new().map_err(|e| format!("HidApi init error: {}", e))?;
        let c_path = CString::new(path).map_err(|e| format!("Invalid HID path: {}", e))?;
        let device = api
            .open_path(&c_path)
            .or_else(|_| {
                for info in api.device_list() {
                    if info.vendor_id() == 0x1A86
                        && info.product_id() == 0xFE07
                        && info.usage_page() == 0xFF00
                    {
                        if let Ok(d) = info.open_device(&api) {
                            return Ok(d);
                        }
                    }
                }
                Err(hidapi::HidError::HidApiError {
                    message: "Device 1A86:FE07 not found".to_string(),
                })
            })
            .map_err(|e| format!("Failed to open HID device: {}", e))?;

        Ok(Self {
            device,
            seq: 1,
            last_brightness: None,
            last_groups: Vec::new(),
        })
    }

    fn next_seq(&mut self) -> u8 {
        self.seq = if self.seq >= 254 { 1 } else { self.seq + 1 };
        self.seq
    }

    fn write_rb(&mut self, action: u8, payload: &[u8]) -> Result<(), String> {
        let total = (6 + payload.len()) as u8;
        let seq = self.next_seq();
        let mut frame = Vec::with_capacity(6 + payload.len());
        frame.push(b'R');
        frame.push(b'B');
        frame.push(total);
        frame.push(seq);
        frame.push(action);
        frame.extend_from_slice(payload);
        let cs: u8 = frame.iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
        frame.push(cs);

        let mut report = [0u8; 65];
        let copy_len = frame.len().min(64);
        report[1..1 + copy_len].copy_from_slice(&frame[..copy_len]);
        self.device
            .write(&report)
            .map_err(|e| format!("HID write error: {}", e))?;
        Ok(())
    }

    fn set_brightness(&mut self, brightness_pct: u8) -> Result<(), String> {
        let hw_val = ((brightness_pct.min(100) as u16 * 255) / 100) as u8;
        if self.last_brightness == Some(hw_val) {
            return Ok(());
        }
        self.write_rb(0x87, &[hw_val])?;
        self.last_brightness = Some(hw_val);
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Seg {
    start: u8,
    end: u8,
    r: f32,
    g: f32,
    b: f32,
    len: f32,
}

fn compress_to_groups(colors: &[(u8, u8, u8)], max_groups: usize) -> Vec<[u8; 5]> {
    let n = colors.len().min(253);
    if n == 0 {
        return vec![];
    }

    // Check uniform color fast path
    let first = colors[0];
    if colors[..n].iter().all(|&c| c == first) {
        return vec![[1, first.0, first.1, first.2, 254]];
    }

    let mut segs: Vec<Seg> = Vec::with_capacity(n);
    for (i, &(r, g, b)) in colors[..n].iter().enumerate() {
        let idx = (i + 1) as u8;
        if let Some(last) = segs.last_mut() {
            if (last.r as u8) == r && (last.g as u8) == g && (last.b as u8) == b {
                last.end = idx;
                last.len += 1.0;
                continue;
            }
        }
        segs.push(Seg {
            start: idx,
            end: idx,
            r: r as f32,
            g: g as f32,
            b: b as f32,
            len: 1.0,
        });
    }

    // Adaptively merge adjacent segments with minimum color distance until <= max_groups
    while segs.len() > max_groups && segs.len() > 1 {
        let mut best_idx = 0;
        let mut best_cost = f32::MAX;
        for i in 0..segs.len() - 1 {
            let a = segs[i];
            let b = segs[i + 1];
            let dr = a.r - b.r;
            let dg = a.g - b.g;
            let db = a.b - b.b;
            let cost = (dr * dr + dg * dg + db * db) * (a.len + b.len);
            if cost < best_cost {
                best_cost = cost;
                best_idx = i;
            }
        }
        let a = segs[best_idx];
        let b = segs[best_idx + 1];
        let total = a.len + b.len;
        segs[best_idx] = Seg {
            start: a.start,
            end: b.end,
            r: (a.r * a.len + b.r * b.len) / total,
            g: (a.g * a.len + b.g * b.len) / total,
            b: (a.b * a.len + b.b * b.len) / total,
            len: total,
        };
        segs.remove(best_idx + 1);
    }

    if let Some(last) = segs.last_mut() {
        last.end = 254;
    }

    segs.into_iter()
        .map(|s| [s.start, s.r.round() as u8, s.g.round() as u8, s.b.round() as u8, s.end])
        .collect()
}

impl LightDriver for RobobloqHidDriver {
    fn send_frame(
        &mut self,
        colors: &[(u8, u8, u8)],
        brightness: u8,
        max_packets: u8,
    ) -> Result<(), String> {
        if colors.is_empty() {
            return Ok(());
        }
        let prev_b = self.last_brightness;
        self.set_brightness(brightness)?;

        let max_groups = (max_packets.clamp(1, 3) as usize) * 11;
        let groups = compress_to_groups(colors, max_groups);

        if prev_b == self.last_brightness && groups == self.last_groups {
            return Ok(());
        }

        for chunk in groups.chunks(11) {
            let mut payload = Vec::with_capacity(chunk.len() * 5);
            for g in chunk {
                payload.extend_from_slice(g);
            }
            self.write_rb(0x86, &payload)?;
        }
        self.last_groups = groups;
        Ok(())
    }

    fn turn_off(&mut self) -> Result<(), String> {
        self.last_groups.clear();
        self.write_rb(0x86, &[1, 0, 0, 0, 254])?;
        self.last_brightness = Some(0);
        self.write_rb(0x87, &[0])
    }

    fn test_orange_pulse(&mut self) -> Result<(), String> {
        self.last_groups.clear();
        self.write_rb(0x86, &[1, 255, 95, 0, 254])?;
        for step in (0..=255).step_by(15) {
            self.last_brightness = None;
            self.write_rb(0x87, &[step as u8])?;
            thread::sleep(Duration::from_millis(22));
        }
        thread::sleep(Duration::from_millis(120));
        for step in (0..=255).rev().step_by(15) {
            self.write_rb(0x87, &[step as u8])?;
            thread::sleep(Duration::from_millis(22));
        }
        self.write_rb(0x87, &[0])?;
        self.last_brightness = Some(0);
        Ok(())
    }
}
