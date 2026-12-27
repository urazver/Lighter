use super::LightDriver;
use serialport::SerialPort;
use std::io::Write;
use std::thread;
use std::time::Duration;

pub struct AdalightSerialDriver {
    port: Box<dyn SerialPort>,
}

impl AdalightSerialDriver {
    pub fn open(port_name: &str) -> Result<Self, String> {
        let port = serialport::new(port_name, 115_200)
            .timeout(Duration::from_millis(100))
            .open()
            .map_err(|e| format!("Failed to open COM port {}: {}", port_name, e))?;
        Ok(Self { port })
    }
}

impl LightDriver for AdalightSerialDriver {
    fn send_frame(
        &mut self,
        colors: &[(u8, u8, u8)],
        brightness: u8,
        _max_packets: u8,
    ) -> Result<(), String> {
        if colors.is_empty() {
            return Ok(());
        }
        let count_minus_1 = colors.len().saturating_sub(1);
        let hi = ((count_minus_1 >> 8) & 0xFF) as u8;
        let lo = (count_minus_1 & 0xFF) as u8;
        let chk = hi ^ lo ^ 0x55;
        let scale = brightness.min(100) as f32 / 100.0;

        let mut buf = Vec::with_capacity(6 + colors.len() * 3);
        buf.extend_from_slice(&[b'A', b'd', b'a', hi, lo, chk]);
        for &(r, g, b) in colors {
            buf.push((r as f32 * scale) as u8);
            buf.push((g as f32 * scale) as u8);
            buf.push((b as f32 * scale) as u8);
        }
        self.port
            .write_all(&buf)
            .map_err(|e| format!("Serial write error: {}", e))
    }

    fn turn_off(&mut self) -> Result<(), String> {
        let off = vec![(0u8, 0u8, 0u8); 60];
        self.send_frame(&off, 0, 1)
    }

    fn test_orange_pulse(&mut self) -> Result<(), String> {
        let leds = vec![(255u8, 95u8, 0u8); 60];
        for b in (0..=100).step_by(8) {
            self.send_frame(&leds, b as u8, 1)?;
            thread::sleep(Duration::from_millis(22));
        }
        thread::sleep(Duration::from_millis(100));
        for b in (0..=100).rev().step_by(8) {
            self.send_frame(&leds, b as u8, 1)?;
            thread::sleep(Duration::from_millis(22));
        }
        self.turn_off()
    }
}
