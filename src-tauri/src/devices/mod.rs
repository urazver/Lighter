pub mod adalight_serial;
pub mod kingston_fury_ddr5;
pub mod lamp_array;
pub mod openrgb_sdk;
pub mod robobloq_hid;

use crate::models::DiscoveredDevice;
use hidapi::HidApi;

pub trait LightDriver: Send {
    fn send_frame(
        &mut self,
        colors: &[(u8, u8, u8)],
        brightness: u8,
        max_packets: u8,
    ) -> Result<(), String>;
    fn turn_off(&mut self) -> Result<(), String>;
    fn test_orange_pulse(&mut self) -> Result<(), String>;
}

pub fn scan_devices() -> Vec<DiscoveredDevice> {
    let mut results = Vec::new();

    // 1. Scan USB HID devices
    if let Ok(api) = HidApi::new() {
        for dev in api.device_list() {
            let vid = dev.vendor_id();
            let pid = dev.product_id();
            let usage_page = dev.usage_page();
            // 1A86:FE07 Robobloq / SyncLight / QuikLight (Vendor Usage Page 0xFF00)
            if vid == 0x1A86 && pid == 0xFE07 && usage_page == 0xFF00 {
                let path = dev.path().to_string_lossy().to_string();
                let product = dev
                    .product_string()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "SyncLight USB-HID".to_string());
                results.push(DiscoveredDevice {
                    id: format!("hid-{:04x}-{:04x}-{}", vid, pid, results.len()),
                    name: format!("{} (USB HID)", product),
                    protocol: "robobloq_hid".to_string(),
                    path,
                    vid: Some(vid),
                    pid: Some(pid),
                    details: format!("VID:{:04X} PID:{:04X} · Robobloq/SyncLight", vid, pid),
                    led_count_hint: Some(60),
                });
            }
        }
    }

    // 2. Scan Serial / COM ports (Adalight / CH340 / CP210x / FTDI / Arduino)
    if let Ok(ports) = serialport::available_ports() {
        for port in ports {
            if let serialport::SerialPortType::UsbPort(usb) = &port.port_type {
                let product = usb
                    .product
                    .clone()
                    .unwrap_or_else(|| "USB Serial LED".to_string());
                results.push(DiscoveredDevice {
                    id: format!("serial-{}", port.port_name),
                    name: format!("{} ({})", product, port.port_name),
                    protocol: "adalight_serial".to_string(),
                    path: port.port_name.clone(),
                    vid: Some(usb.vid),
                    pid: Some(usb.pid),
                    details: format!(
                        "COM {} · VID:{:04X} PID:{:04X} · Adalight",
                        port.port_name, usb.vid, usb.pid
                    ),
                    led_count_hint: Some(60),
                });
            }
        }
    }

    // 3. Scan native HID LampArray (Windows Dynamic Lighting: Motherboards, AIO, Mice, Keyboards)
    results.extend(lamp_array::scan_lamp_array_devices());

    // 4. Scan native Kingston Fury DDR5 RAM over SMBus (via bundled signed InpOutx64)
    results.extend(kingston_fury_ddr5::scan_kingston_fury_ddr5());

    // 5. Scan OpenRGB SDK Server if already running in background
    results.extend(openrgb_sdk::scan_openrgb_devices());

    results
}

pub fn open_driver(protocol: &str, path: &str) -> Result<Box<dyn LightDriver>, String> {
    match protocol {
        "robobloq_hid" => Ok(Box::new(robobloq_hid::RobobloqHidDriver::open(path)?)),
        "adalight_serial" => Ok(Box::new(adalight_serial::AdalightSerialDriver::open(path)?)),
        "lamp_array" => Ok(Box::new(lamp_array::LampArrayDriver::open(path)?)),
        "kingston_fury_ddr5" => Ok(Box::new(kingston_fury_ddr5::KingstonFuryDdr5Driver::open(path)?)),
        "openrgb_sdk" => Ok(Box::new(openrgb_sdk::OpenRgbDriver::open(path)?)),
        _ => Err(format!("Unsupported protocol: {}", protocol)),
    }
}

pub fn test_device_orange(protocol: &str, path: &str) -> Result<(), String> {
    let mut drv = open_driver(protocol, path)?;
    drv.test_orange_pulse()
}
