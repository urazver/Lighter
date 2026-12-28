use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredDevice {
    pub id: String,
    pub name: String,
    pub protocol: String, // "robobloq_hid" | "adalight_serial" | "openrgb_sdk"
    pub path: String,
    pub vid: Option<u16>,
    pub pid: Option<u16>,
    pub details: String,
    #[serde(default)]
    pub led_count_hint: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LedPoint {
    pub index: usize,
    /// Normalized X coordinate (0.0 .. 1.0) on the virtual canvas
    pub x: f32,
    /// Normalized Y coordinate (0.0 .. 1.0) on the virtual canvas
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SideCounts {
    pub left: usize,
    pub top: usize,
    pub right: usize,
    pub bottom: usize,
}

impl Default for SideCounts {
    fn default() -> Self {
        Self {
            left: 11,
            top: 20,
            right: 11,
            bottom: 18,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceConfig {
    pub id: String,
    pub name: String,
    pub protocol: String,
    pub path: String,
    pub enabled: bool,
    pub led_count: usize,
    pub layout_preset: String, // "monitor" | "u_shape" | "line_bottom" | "custom"
    #[serde(default = "default_start_corner")]
    pub start_corner: String, // "bottom_left" | "top_left" | "top_right" | "bottom_right"
    #[serde(default = "default_direction")]
    pub direction: String, // "cw" | "ccw"
    #[serde(default)]
    pub sides: SideCounts,
    pub led_points: Vec<LedPoint>,
    pub mode_config: DeviceModeConfig,
}

fn default_start_corner() -> String {
    "bottom_left".to_string()
}

fn default_direction() -> String {
    "cw".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub id: String,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorLayoutItem {
    pub monitor_id: String,
    pub name: String,
    pub enabled: bool,
    /// Virtual canvas position (normalized or pixel-scaled in UI)
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AmbientPreset {
    pub id: String,
    pub name: String,
    pub brightness: u8,
    pub smoothness: u8,
    pub zone_depth: u8, // 5..50 (%)
    pub saturation: u8, // 50..200 (%)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AmbientConfig {
    pub brightness: u8,
    pub smoothness: u8,
    pub zone_depth: u8, // 5..50 (%)
    pub saturation: u8, // 50..200 (%)
    #[serde(default = "default_max_packets")]
    pub max_hid_packets: u8, // 1 = 60 FPS, 2 = 30 FPS high detail
    #[serde(default = "default_ambient_floor")]
    pub ambient_floor: u8, // 0..25 (%)
    #[serde(default = "default_true")]
    pub black_bar_removal: bool,
    #[serde(default = "default_wb")]
    pub white_balance_r: u8, // 50..100 (%)
    #[serde(default = "default_wb")]
    pub white_balance_g: u8,
    #[serde(default = "default_wb")]
    pub white_balance_b: u8,
    pub monitors: Vec<MonitorLayoutItem>,
    pub active_preset_id: Option<String>,
    pub presets: Vec<AmbientPreset>,
}

fn default_max_packets() -> u8 {
    1
}
fn default_ambient_floor() -> u8 {
    4
}
fn default_true() -> bool {
    true
}
fn default_wb() -> u8 {
    100
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorRotationRule {
    pub id: String,
    /// "HH:MM" for clock mode
    pub time_of_day: String,
    pub color: String, // "#RRGGBB"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StaticConfig {
    pub color: String,
    pub brightness: u8,
    pub timer_enabled: bool,
    /// "interval" | "clock"
    pub timer_mode: String,
    pub interval_hours: u32,
    pub interval_minutes: u32,
    pub interval_seconds: u32,
    pub rotations: Vec<ColorRotationRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnimationConfig {
    /// "pulse" | "gradient" | "audio"
    pub effect: String,
    pub color: String,
    pub secondary_color: String,
    pub brightness: u8,
    pub speed: u8,
    pub sensitivity: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceModeConfig {
    pub power: bool,
    /// "ambient" | "static" | "animation"
    pub mode: String,
    pub ambient: AmbientConfig,
    pub static_cfg: StaticConfig,
    pub animation: AnimationConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub control_all: bool,
    pub global_mode: DeviceModeConfig,
    pub devices: Vec<DeviceConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub language: String, // "ru" | "en"
    pub autostart: bool,
    pub minimize_to_tray: bool,
    pub turn_off_on_sleep: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStateConfig {
    pub onboarded: bool,
    pub has_device: bool,
    pub control_all: bool,
    pub selected_device_id: Option<String>,
    pub global_mode: DeviceModeConfig,
    pub devices: Vec<DeviceConfig>,
    pub profiles: Vec<Profile>,
    pub active_profile_id: Option<String>,
    pub settings: AppSettings,
}

impl Default for DeviceModeConfig {
    fn default() -> Self {
        Self {
            power: true,
            mode: "ambient".to_string(),
            ambient: AmbientConfig {
                brightness: 85,
                smoothness: 35,
                zone_depth: 18,
                saturation: 120,
                max_hid_packets: 1,
                ambient_floor: 4,
                black_bar_removal: true,
                white_balance_r: 100,
                white_balance_g: 100,
                white_balance_b: 100,
                monitors: vec![],
                active_preset_id: Some("preset-balanced".to_string()),
                presets: vec![
                    AmbientPreset {
                        id: "preset-balanced".to_string(),
                        name: "Сбалансированный".to_string(),
                        brightness: 85,
                        smoothness: 45,
                        zone_depth: 18,
                        saturation: 115,
                    },
                    AmbientPreset {
                        id: "preset-cinema".to_string(),
                        name: "Кино".to_string(),
                        brightness: 70,
                        smoothness: 70,
                        zone_depth: 22,
                        saturation: 110,
                    },
                    AmbientPreset {
                        id: "preset-gaming".to_string(),
                        name: "Игры".to_string(),
                        brightness: 100,
                        smoothness: 20,
                        zone_depth: 15,
                        saturation: 135,
                    },
                ],
            },
            static_cfg: StaticConfig {
                color: "#FF6A00".to_string(),
                brightness: 85,
                timer_enabled: false,
                timer_mode: "clock".to_string(),
                interval_hours: 0,
                interval_minutes: 30,
                interval_seconds: 0,
                rotations: vec![ColorRotationRule {
                    id: "rot-1".to_string(),
                    time_of_day: "15:00".to_string(),
                    color: "#3B82F6".to_string(),
                }],
            },
            animation: AnimationConfig {
                effect: "gradient".to_string(),
                color: "#FF6A00".to_string(),
                secondary_color: "#3B82F6".to_string(),
                brightness: 85,
                speed: 55,
                sensitivity: 75,
            },
        }
    }
}

impl Default for AppStateConfig {
    fn default() -> Self {
        Self {
            onboarded: false,
            has_device: false,
            control_all: true,
            selected_device_id: None,
            global_mode: DeviceModeConfig::default(),
            devices: vec![],
            profiles: vec![],
            active_profile_id: None,
            settings: AppSettings {
                language: "ru".to_string(),
                autostart: false,
                minimize_to_tray: true,
                turn_off_on_sleep: true,
            },
        }
    }
}

pub fn generate_led_points_detailed(
    sides: &SideCounts,
    preset: &str,
    start_corner: &str,
    direction: &str,
) -> Vec<LedPoint> {
    let mut pts = Vec::new();
    match preset {
        "line_bottom" => {
            let count = (sides.left + sides.top + sides.right + sides.bottom).max(1);
            for i in 0..count {
                let t = if count == 1 { 0.5 } else { i as f32 / (count - 1) as f32 };
                let x = if direction == "ccw" {
                    0.92 - t * 0.84
                } else {
                    0.08 + t * 0.84
                };
                pts.push(LedPoint {
                    index: i,
                    x,
                    y: 0.88,
                });
            }
        }
        _ => {
            // Build perimeter sides in CW order: Left (up), Top (right), Right (down), Bottom (left)
            let push_side = |out: &mut Vec<(f32, f32)>, n: usize, x0: f32, y0: f32, x1: f32, y1: f32| {
                for i in 0..n {
                    let t = if n <= 1 { 0.5 } else { i as f32 / (n - 1) as f32 };
                    out.push((x0 + (x1 - x0) * t, y0 + (y1 - y0) * t));
                }
            };

            let mut cw_pts: Vec<(f32, f32)> = Vec::new();
            // Corners in CW order:
            // 0: bottom_left -> Left -> 1: top_left -> Top -> 2: top_right -> Right -> 3: bottom_right -> Bottom
            let mut side_lists: [Vec<(f32, f32)>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
            push_side(&mut side_lists[0], sides.left, 0.08, 0.86, 0.08, 0.12);
            push_side(&mut side_lists[1], sides.top, 0.08, 0.12, 0.92, 0.12);
            push_side(&mut side_lists[2], sides.right, 0.92, 0.12, 0.92, 0.86);
            if preset != "u_shape" {
                push_side(&mut side_lists[3], sides.bottom, 0.92, 0.86, 0.08, 0.86);
            }

            let start_idx = match start_corner {
                "top_left" => 1,
                "top_right" => 2,
                "bottom_right" => 3,
                _ => 0, // bottom_left
            };

            if direction == "ccw" {
                // Walk backwards from start_idx
                for step in 0..4 {
                    let s = (start_idx + 4 - 1 - step) % 4;
                    for &p in side_lists[s].iter().rev() {
                        cw_pts.push(p);
                    }
                }
            } else {
                for step in 0..4 {
                    let s = (start_idx + step) % 4;
                    for &p in &side_lists[s] {
                        cw_pts.push(p);
                    }
                }
            }

            for (i, (x, y)) in cw_pts.into_iter().enumerate() {
                pts.push(LedPoint { index: i, x, y });
            }
        }
    }
    if pts.is_empty() {
        pts.push(LedPoint { index: 0, x: 0.5, y: 0.5 });
    }
    pts
}

pub fn default_sides_for_count(count: usize, preset: &str) -> SideCounts {
    let count = count.max(1);
    match preset {
        "line_bottom" => SideCounts {
            left: 0,
            top: 0,
            right: 0,
            bottom: count,
        },
        "u_shape" => {
            let side = (count as f32 * 0.27).round() as usize;
            let top = count.saturating_sub(side * 2);
            SideCounts {
                left: side,
                top,
                right: side,
                bottom: 0,
            }
        }
        _ => {
            let side = (count as f32 * 0.18).round() as usize;
            let top = (count as f32 * 0.32).round() as usize;
            let bottom = count.saturating_sub(side * 2 + top);
            SideCounts {
                left: side,
                top,
                right: side,
                bottom,
            }
        }
    }
}

pub fn generate_led_points(count: usize, preset: &str) -> Vec<LedPoint> {
    let sides = default_sides_for_count(count, preset);
    generate_led_points_detailed(&sides, preset, "bottom_left", "cw")
}
