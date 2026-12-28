use super::LightDriver;
use crate::models::DiscoveredDevice;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::thread;
use std::time::Duration;

const OPENRGB_PORT: u16 = 6742;
const PKT_REQUEST_CONTROLLER_COUNT: u32 = 0;
const PKT_REQUEST_CONTROLLER_DATA: u32 = 1;
const PKT_REQUEST_PROTOCOL_VERSION: u32 = 40;
const PKT_SET_CLIENT_NAME: u32 = 50;
const PKT_UPDATE_LEDS: u32 = 1050;
const PKT_UPDATE_MODE: u32 = 1101;

struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    fn u16(&mut self) -> Option<u16> {
        let b = self.buf.get(self.pos..self.pos + 2)?;
        self.pos += 2;
        Some(u16::from_le_bytes([b[0], b[1]]))
    }
    fn u32(&mut self) -> Option<u32> {
        let b = self.buf.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn i32(&mut self) -> Option<i32> {
        let b = self.buf.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn string(&mut self) -> Option<String> {
        let len = self.u16()? as usize;
        let b = self.buf.get(self.pos..self.pos + len)?;
        self.pos += len;
        let s = String::from_utf8_lossy(b);
        Some(s.trim_end_matches('\0').to_string())
    }
    fn skip(&mut self, n: usize) -> Option<()> {
        if self.pos + n > self.buf.len() {
            return None;
        }
        self.pos += n;
        Some(())
    }
}

fn send_packet(stream: &mut TcpStream, dev_idx: u32, pkt_id: u32, data: &[u8]) -> Result<(), String> {
    let mut hdr = [0u8; 16];
    hdr[0..4].copy_from_slice(b"ORGB");
    hdr[4..8].copy_from_slice(&dev_idx.to_le_bytes());
    hdr[8..12].copy_from_slice(&pkt_id.to_le_bytes());
    hdr[12..16].copy_from_slice(&(data.len() as u32).to_le_bytes());
    stream.write_all(&hdr).map_err(|e| e.to_string())?;
    if !data.is_empty() {
        stream.write_all(data).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn recv_packet(stream: &mut TcpStream) -> Result<(u32, u32, Vec<u8>), String> {
    let mut hdr = [0u8; 16];
    stream.read_exact(&mut hdr).map_err(|e| e.to_string())?;
    if &hdr[0..4] != b"ORGB" {
        return Err("Invalid OpenRGB magic".to_string());
    }
    let dev_idx = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]);
    let pkt_id = u32::from_le_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]);
    let len = u32::from_le_bytes([hdr[12], hdr[13], hdr[14], hdr[15]]) as usize;
    let mut data = vec![0u8; len.min(1024 * 1024)];
    if len > 0 {
        stream.read_exact(&mut data).map_err(|e| e.to_string())?;
    }
    Ok((dev_idx, pkt_id, data))
}

fn connect_openrgb() -> Result<(TcpStream, u32), String> {
    let addr: SocketAddr = format!("127.0.0.1:{}", OPENRGB_PORT)
        .parse()
        .map_err(|e: std::net::AddrParseError| e.to_string())?;
    let mut stream =
        TcpStream::connect_timeout(&addr, Duration::from_millis(250)).map_err(|e| e.to_string())?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(400)));
    let _ = stream.set_nodelay(true);

    // Negotiate protocol version 2
    send_packet(&mut stream, 0, PKT_REQUEST_PROTOCOL_VERSION, &2u32.to_le_bytes())?;
    let version = match recv_packet(&mut stream) {
        Ok((_, _, d)) if d.len() >= 4 => u32::from_le_bytes([d[0], d[1], d[2], d[3]]).min(2),
        _ => 0,
    };

    let client_name = b"RAPID AOURUS\0";
    let _ = send_packet(&mut stream, 0, PKT_SET_CLIENT_NAME, client_name);

    Ok((stream, version))
}

struct ParsedController {
    name: String,
    vendor: String,
    num_leds: usize,
    direct_mode_idx: Option<(usize, Vec<u8>)>,
}

fn parse_controller_data(data: &[u8], proto_ver: u32) -> Option<ParsedController> {
    let mut c = Cursor::new(data);
    let _data_size = c.u32()?;
    let _ctrl_type = c.i32()?;
    let name = c.string()?;
    let vendor = if proto_ver >= 1 { c.string()? } else { String::new() };
    let _desc = c.string()?;
    let _ver = c.string()?;
    let _serial = c.string()?;
    let _loc = c.string()?;

    let num_modes = c.u16()? as usize;
    let _active_mode = c.i32()?;
    let mut direct_mode_idx = None;

    for m_idx in 0..num_modes {
        let mode_start = c.pos;
        let mode_name = c.string()?;
        let _mode_val = c.i32()?;
        let _flags = c.u32()?;
        let _speed_min = c.u32()?;
        let _speed_max = c.u32()?;
        if proto_ver >= 3 {
            let _br_min = c.u32()?;
            let _br_max = c.u32()?;
        }
        let _colors_min = c.u32()?;
        let _colors_max = c.u32()?;
        let _speed = c.u32()?;
        if proto_ver >= 3 {
            let _br = c.u32()?;
        }
        let _dir = c.u32()?;
        let _color_mode = c.u32()?;
        let num_mode_colors = c.u16()? as usize;
        c.skip(num_mode_colors * 4)?;
        let mode_end = c.pos;

        if mode_name.eq_ignore_ascii_case("Direct") {
            direct_mode_idx = Some((m_idx, data[mode_start..mode_end].to_vec()));
        }
    }

    // Zones
    let num_zones = c.u16()? as usize;
    for _ in 0..num_zones {
        let _zname = c.string()?;
        let _ztype = c.i32()?;
        let _zmin = c.u32()?;
        let _zmax = c.u32()?;
        let _zcnt = c.u32()?;
        let mat_len = c.u16()? as usize;
        if mat_len > 0 {
            let _mh = c.u32()?;
            let _mw = c.u32()?;
            // matrix_len in OpenRGB is byte count or element count; skip remaining bytes safely
            if mat_len > 8 {
                let _ = c.skip(mat_len.saturating_sub(8));
            }
        }
    }

    let num_leds = c.u16().unwrap_or(1) as usize;
    Some(ParsedController {
        name,
        vendor,
        num_leds: num_leds.max(1),
        direct_mode_idx,
    })
}

pub fn is_openrgb_running() -> bool {
    let addr: SocketAddr = format!("127.0.0.1:{}", OPENRGB_PORT).parse().unwrap();
    TcpStream::connect_timeout(&addr, Duration::from_millis(120)).is_ok()
}

pub fn scan_openrgb_devices() -> Vec<DiscoveredDevice> {
    let Ok((mut stream, proto_ver)) = connect_openrgb() else {
        return vec![];
    };
    if send_packet(&mut stream, 0, PKT_REQUEST_CONTROLLER_COUNT, &[]).is_err() {
        return vec![];
    }
    let count = match recv_packet(&mut stream) {
        Ok((_, _, d)) if d.len() >= 4 => u32::from_le_bytes([d[0], d[1], d[2], d[3]]),
        _ => return vec![],
    };

    let mut out = Vec::new();
    for idx in 0..count {
        if send_packet(
            &mut stream,
            idx,
            PKT_REQUEST_CONTROLLER_DATA,
            &proto_ver.to_le_bytes(),
        )
        .is_err()
        {
            continue;
        }
        if let Ok((_, _, data)) = recv_packet(&mut stream) {
            if let Some(parsed) = parse_controller_data(&data, proto_ver) {
                let title = if parsed.vendor.is_empty() || parsed.name.contains(&parsed.vendor) {
                    parsed.name.clone()
                } else {
                    format!("{} {}", parsed.vendor, parsed.name)
                };
                out.push(DiscoveredDevice {
                    id: format!("openrgb-{}", idx),
                    name: format!("{} (OpenRGB)", title),
                    protocol: "openrgb_sdk".to_string(),
                    path: format!("127.0.0.1:{}:{}", OPENRGB_PORT, idx),
                    vid: None,
                    pid: None,
                    details: format!("OpenRGB SDK #{} · {} LEDs", idx, parsed.num_leds),
                    led_count_hint: Some(parsed.num_leds),
                });
            }
        }
    }
    out
}

pub struct OpenRgbDriver {
    stream: TcpStream,
    dev_idx: u32,
    num_leds: usize,
}

impl OpenRgbDriver {
    pub fn open(path: &str) -> Result<Self, String> {
        let dev_idx: u32 = path
            .rsplit(':')
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| format!("Invalid OpenRGB path: {}", path))?;

        let (mut stream, proto_ver) = connect_openrgb()?;
        send_packet(
            &mut stream,
            dev_idx,
            PKT_REQUEST_CONTROLLER_DATA,
            &proto_ver.to_le_bytes(),
        )?;
        let (_, _, data) = recv_packet(&mut stream)?;
        let parsed = parse_controller_data(&data, proto_ver)
            .ok_or_else(|| "Failed to parse OpenRGB controller".to_string())?;

        // Switch controller to Direct mode if available
        if let Some((mode_idx, mode_bytes)) = parsed.direct_mode_idx {
            let mut payload = Vec::with_capacity(8 + mode_bytes.len());
            let total_size = (8 + mode_bytes.len()) as u32;
            payload.extend_from_slice(&total_size.to_le_bytes());
            payload.extend_from_slice(&(mode_idx as i32).to_le_bytes());
            payload.extend_from_slice(&mode_bytes);
            let _ = send_packet(&mut stream, dev_idx, PKT_UPDATE_MODE, &payload);
        }

        Ok(Self {
            stream,
            dev_idx,
            num_leds: parsed.num_leds,
        })
    }
}

impl LightDriver for OpenRgbDriver {
    fn send_frame(
        &mut self,
        colors: &[(u8, u8, u8)],
        brightness: u8,
        _max_packets: u8,
    ) -> Result<(), String> {
        if colors.is_empty() {
            return Ok(());
        }
        let scale = brightness.min(100) as f32 / 100.0;
        let n = self.num_leds.max(1);
        let data_size = (4 + 2 + n * 4) as u32;
        let mut payload = Vec::with_capacity(data_size as usize);
        payload.extend_from_slice(&data_size.to_le_bytes());
        payload.extend_from_slice(&(n as u16).to_le_bytes());

        for i in 0..n {
            let src_idx = (i * colors.len()) / n;
            let (r, g, b) = colors[src_idx];
            payload.push((r as f32 * scale) as u8);
            payload.push((g as f32 * scale) as u8);
            payload.push((b as f32 * scale) as u8);
            payload.push(0);
        }

        send_packet(&mut self.stream, self.dev_idx, PKT_UPDATE_LEDS, &payload)
    }

    fn turn_off(&mut self) -> Result<(), String> {
        let off = vec![(0u8, 0u8, 0u8); self.num_leds.max(1)];
        self.send_frame(&off, 0, 1)
    }

    fn test_orange_pulse(&mut self) -> Result<(), String> {
        let orange = vec![(255u8, 95u8, 0u8); self.num_leds.max(1)];
        for b in (0..=100).step_by(8) {
            self.send_frame(&orange, b as u8, 1)?;
            thread::sleep(Duration::from_millis(22));
        }
        thread::sleep(Duration::from_millis(100));
        for b in (0..=100).rev().step_by(8) {
            self.send_frame(&orange, b as u8, 1)?;
            thread::sleep(Duration::from_millis(22));
        }
        self.turn_off()
    }
}
