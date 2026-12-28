use crate::audio::AudioLevelMonitor;
use crate::capture::{get_monitors, sample_leds_for_monitors, CapturedMonitor, ScreenCapturer};
use crate::devices::{open_driver, LightDriver};
use crate::models::{AppStateConfig, DeviceModeConfig, MonitorLayoutItem};
use chrono::Local;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

#[derive(Default)]
struct StaticTimerTracker {
    last_interval_switch: Option<Instant>,
    cycle_index: usize,
    last_clock_stamp: String, // "YYYY-MM-DD HH:MM"
    last_timer_key: String,
}

pub struct EngineState {
    pub config: Arc<Mutex<AppStateConfig>>,
    pub paused_for_test: Arc<AtomicBool>,
    pub _preview_colors: Arc<Mutex<HashMap<String, Vec<[u8; 3]>>>>,
}

impl EngineState {
    pub fn start(app: AppHandle, initial_config: AppStateConfig) -> Self {
        let config = Arc::new(Mutex::new(initial_config));
        let paused_for_test = Arc::new(AtomicBool::new(false));
        let preview_colors = Arc::new(Mutex::new(HashMap::new()));

        let cfg_clone = config.clone();
        let pause_clone = paused_for_test.clone();
        let prev_clone = preview_colors.clone();

        thread::spawn(move || {
            engine_loop(app, cfg_clone, pause_clone, prev_clone);
        });

        Self {
            config,
            paused_for_test,
            _preview_colors: preview_colors,
        }
    }
}

fn parse_hex(hex: &str) -> (u8, u8, u8) {
    let s = hex.trim().trim_start_matches('#');
    if s.len() >= 6 {
        let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(255);
        let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(106);
        let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
        (r, g, b)
    } else {
        (255, 106, 0)
    }
}

fn lerp_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    let t = t.clamp(0.0, 1.0);
    (
        (a.0 as f32 + (b.0 as f32 - a.0 as f32) * t) as u8,
        (a.1 as f32 + (b.1 as f32 - a.1 as f32) * t) as u8,
        (a.2 as f32 + (b.2 as f32 - a.2 as f32) * t) as u8,
    )
}

fn compute_static_color(mode: &DeviceModeConfig, tracker: &mut StaticTimerTracker) -> (u8, u8, u8) {
    let sc = &mode.static_cfg;
    let base = parse_hex(&sc.color);
    if !sc.timer_enabled || sc.rotations.is_empty() {
        return base;
    }

    let mut palette = Vec::with_capacity(1 + sc.rotations.len());
    palette.push(base);
    for r in &sc.rotations {
        palette.push(parse_hex(&r.color));
    }

    let key = format!("{}:{}:{}", sc.timer_mode, sc.rotations.len(), sc.color);
    if tracker.last_timer_key != key {
        tracker.last_timer_key = key;
        tracker.cycle_index = 0;
        tracker.last_interval_switch = Some(Instant::now());
        tracker.last_clock_stamp.clear();
    }

    if sc.timer_mode == "interval" {
        let secs = (sc.interval_hours as u64) * 3600
            + (sc.interval_minutes as u64) * 60
            + (sc.interval_seconds as u64);
        let dur = Duration::from_secs(secs.max(1));
        let last = tracker.last_interval_switch.get_or_insert_with(Instant::now);
        if last.elapsed() >= dur {
            tracker.cycle_index = (tracker.cycle_index + 1) % palette.len();
            *last = Instant::now();
        }
        palette[tracker.cycle_index % palette.len()]
    } else {
        // Clock mode: check current local HH:MM
        let now = Local::now();
        let hhmm = now.format("%H:%M").to_string();
        let stamp = now.format("%Y-%m-%d %H:%M").to_string();
        if tracker.last_clock_stamp != stamp {
            if sc.rotations.len() == 1 {
                // Single rotation rule: toggles between base and rotation[0] every day at that time
                if sc.rotations[0].time_of_day == hhmm {
                    tracker.cycle_index = (tracker.cycle_index + 1) % 2;
                    tracker.last_clock_stamp = stamp;
                }
            } else {
                // Multiple rotation rules: switch to the rule matching current HH:MM
                for (idx, rule) in sc.rotations.iter().enumerate() {
                    if rule.time_of_day == hhmm {
                        tracker.cycle_index = idx + 1;
                        tracker.last_clock_stamp = stamp;
                        break;
                    }
                }
            }
        }
        palette[tracker.cycle_index % palette.len()]
    }
}

fn default_monitor_layout(monitors: &[crate::models::MonitorInfo]) -> Vec<MonitorLayoutItem> {
    if monitors.is_empty() {
        return vec![];
    }
    let min_x = monitors.iter().map(|m| m.x).min().unwrap_or(0) as f32;
    let min_y = monitors.iter().map(|m| m.y).min().unwrap_or(0) as f32;
    let max_x = monitors.iter().map(|m| m.x + m.width).max().unwrap_or(1920) as f32;
    let max_y = monitors.iter().map(|m| m.y + m.height).max().unwrap_or(1080) as f32;
    let span_w = (max_x - min_x).max(1.0);
    let span_h = (max_y - min_y).max(1.0);

    monitors
        .iter()
        .map(|m| MonitorLayoutItem {
            monitor_id: m.id.clone(),
            name: m.name.clone(),
            enabled: m.is_primary || monitors.len() == 1,
            x: 0.1 + ((m.x as f32 - min_x) / span_w) * 0.8,
            y: 0.15 + ((m.y as f32 - min_y) / span_h) * 0.7,
            width: (m.width as f32 / span_w) * 0.8,
            height: (m.height as f32 / span_h) * 0.7,
        })
        .collect()
}

fn engine_loop(
    app: AppHandle,
    config: Arc<Mutex<AppStateConfig>>,
    paused_for_test: Arc<AtomicBool>,
    preview_colors: Arc<Mutex<HashMap<String, Vec<[u8; 3]>>>>,
) {
    let audio = AudioLevelMonitor::start();
    let mut capturer = ScreenCapturer::new();
    let mut drivers: HashMap<String, Box<dyn LightDriver>> = HashMap::new();
    let mut smoothed: HashMap<String, Vec<(f32, f32, f32)>> = HashMap::new();
    let mut was_off: HashMap<String, bool> = HashMap::new();
    let mut timers: HashMap<String, StaticTimerTracker> = HashMap::new();

    let start_time = Instant::now();
    let mut last_monitor_refresh = Instant::now() - Duration::from_secs(10);
    let mut monitors = get_monitors();
    let mut last_emit = Instant::now();
    let mut last_fps_emit = Instant::now();
    let mut fps_frames: u32 = 0;
    let mut last_driver_retry: HashMap<String, Instant> = HashMap::new();

    loop {
        let frame_start = Instant::now();

        if paused_for_test.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(20));
            continue;
        }

        if last_monitor_refresh.elapsed() >= Duration::from_secs(4) {
            monitors = get_monitors();
            last_monitor_refresh = Instant::now();
        }

        let cfg = config.lock().clone();
        if !cfg.has_device || cfg.devices.is_empty() {
            drivers.clear();
            thread::sleep(Duration::from_millis(40));
            continue;
        }

        let mut cap_cache: HashMap<String, CapturedMonitor> = HashMap::new();
        let elapsed_s = start_time.elapsed().as_secs_f32();
        let audio_lvl = audio.current_level();

        let mut frame_preview: HashMap<String, Vec<[u8; 3]>> = HashMap::new();

        for dev in &cfg.devices {
            let mode_cfg: &DeviceModeConfig = if cfg.control_all {
                &cfg.global_mode
            } else {
                &dev.mode_config
            };

            let led_count = dev.led_count.max(1);

            if !dev.enabled || !mode_cfg.power {
                if !was_off.get(&dev.id).copied().unwrap_or(false) {
                    if let Some(drv) = drivers.get_mut(&dev.id) {
                        let _ = drv.turn_off();
                    }
                    was_off.insert(dev.id.clone(), true);
                }
                frame_preview.insert(dev.id.clone(), vec![[0, 0, 0]; led_count]);
                continue;
            }
            was_off.insert(dev.id.clone(), false);

            // Ensure driver is open (retry at most once every 2s on error)
            if !drivers.contains_key(&dev.id) {
                let should_try = last_driver_retry
                    .get(&dev.id)
                    .map(|t| t.elapsed() >= Duration::from_secs(2))
                    .unwrap_or(true);
                if should_try {
                    last_driver_retry.insert(dev.id.clone(), Instant::now());
                    if let Ok(drv) = open_driver(&dev.protocol, &dev.path) {
                        drivers.insert(dev.id.clone(), drv);
                    }
                }
            }

            let (raw_colors, brightness, max_packets): (Vec<(u8, u8, u8)>, u8, u8) =
                match mode_cfg.mode.as_str() {
                    "ambient" => {
                        let layout = if mode_cfg.ambient.monitors.is_empty() {
                            default_monitor_layout(&monitors)
                        } else {
                            mode_cfg.ambient.monitors.clone()
                        };
                        let sampled = sample_leds_for_monitors(
                            &dev.led_points,
                            &layout,
                            &mode_cfg.ambient,
                            &monitors,
                            &mut capturer,
                            &mut cap_cache,
                        );
                        (
                            sampled,
                            mode_cfg.ambient.brightness,
                            mode_cfg.ambient.max_hid_packets,
                        )
                    }
                    "static" => {
                        let tracker = timers.entry(dev.id.clone()).or_default();
                        let col = compute_static_color(mode_cfg, tracker);
                        (vec![col; led_count], mode_cfg.static_cfg.brightness, 1)
                    }
                    "animation" => {
                        let anim = &mode_cfg.animation;
                        let c1 = parse_hex(&anim.color);
                        let c2 = parse_hex(&anim.secondary_color);
                        let speed = (anim.speed.max(1) as f32) / 35.0;
                        let cols = match anim.effect.as_str() {
                            "pulse" => {
                                let t = (elapsed_s * speed * 2.2).sin() * 0.5 + 0.5;
                                let c = lerp_rgb(c1, c2, t);
                                vec![c; led_count]
                            }
                            "audio" => {
                                let sens = (anim.sensitivity.max(10) as f32) / 50.0;
                                let amp = (audio_lvl * sens * 2.8).clamp(0.0, 1.0);
                                let mid = led_count as f32 / 2.0;
                                (0..led_count)
                                    .map(|i| {
                                        let dist = ((i as f32 - mid).abs() / mid.max(1.0))
                                            .clamp(0.0, 1.0);
                                        if dist <= amp {
                                            lerp_rgb(c1, c2, dist)
                                        } else {
                                            let tail =
                                                ((amp * 0.25) * (1.0 - dist)).clamp(0.0, 0.25);
                                            (
                                                (c1.0 as f32 * tail) as u8,
                                                (c1.1 as f32 * tail) as u8,
                                                (c1.2 as f32 * tail) as u8,
                                            )
                                        }
                                    })
                                    .collect()
                            }
                            _ => (0..led_count)
                                .map(|i| {
                                    let phase =
                                        (i as f32 / led_count as f32) + elapsed_s * speed * 0.25;
                                    let t = (phase * std::f32::consts::TAU).sin() * 0.5 + 0.5;
                                    lerp_rgb(c1, c2, t)
                                })
                                .collect(),
                        };
                        (cols, anim.brightness, 1)
                    }
                    _ => (vec![(255, 106, 0); led_count], 85, 1),
                };

            // Apply spatial blur + smooth EMA curve for ambient mode
            let final_colors: Vec<(u8, u8, u8)> = if mode_cfg.mode == "ambient" {
                let n = raw_colors.len();
                let blurred: Vec<(f32, f32, f32)> = if n >= 3 {
                    (0..n)
                        .map(|i| {
                            let weights = [0.12f32, 0.22, 0.32, 0.22, 0.12];
                            let mut r = 0.0f32;
                            let mut g = 0.0f32;
                            let mut b = 0.0f32;
                            for (k, &w) in weights.iter().enumerate() {
                                let off = k as isize - 2;
                                let idx = (i as isize + off).clamp(0, (n - 1) as isize) as usize;
                                r += raw_colors[idx].0 as f32 * w;
                                g += raw_colors[idx].1 as f32 * w;
                                b += raw_colors[idx].2 as f32 * w;
                            }
                            (r, g, b)
                        })
                        .collect()
                } else {
                    raw_colors
                        .iter()
                        .map(|&(r, g, b)| (r as f32, g as f32, b as f32))
                        .collect()
                };

                let smooth = (mode_cfg.ambient.smoothness.min(100) as f32) / 100.0;
                // Base alpha for calm scenes + velocity boost on sudden scene/color changes (fast attack, smooth settle)
                let base_alpha = 0.06 + (1.0 - smooth).powi(2) * 0.84;

                let prev = smoothed
                    .entry(dev.id.clone())
                    .or_insert_with(|| vec![(0.0, 0.0, 0.0); led_count]);
                if prev.len() != led_count {
                    *prev = vec![(0.0, 0.0, 0.0); led_count];
                }
                blurred
                    .iter()
                    .enumerate()
                    .map(|(i, &(r, g, b))| {
                        let (pr, pg, pb) = prev[i];
                        let max_diff = (r - pr).abs().max((g - pg).abs()).max((b - pb).abs()) / 255.0;
                        let alpha = (base_alpha + max_diff * max_diff * 0.65).min(0.96);
                        let nr = pr + (r - pr) * alpha;
                        let ng = pg + (g - pg) * alpha;
                        let nb = pb + (b - pb) * alpha;
                        prev[i] = (nr, ng, nb);
                        (nr.round() as u8, ng.round() as u8, nb.round() as u8)
                    })
                    .collect()
            } else {
                raw_colors
            };

            // Apply Gamma 2.2 only for raw LED strips (LampArray hardware applies its own gamma)
            let use_gamma = mode_cfg.mode == "ambient"
                && (dev.protocol == "robobloq_hid" || dev.protocol == "adalight_serial");
            let gamma_colors: Vec<(u8, u8, u8)> = if use_gamma {
                final_colors
                    .iter()
                    .map(|&(r, g, b)| {
                        let gr = ((r as f32 / 255.0).powf(2.2) * 255.0).round() as u8;
                        let gg = ((g as f32 / 255.0).powf(2.2) * 255.0).round() as u8;
                        let gb = ((b as f32 / 255.0).powf(2.2) * 255.0).round() as u8;
                        (gr, gg, gb)
                    })
                    .collect()
            } else {
                final_colors.clone()
            };

            if let Some(drv) = drivers.get_mut(&dev.id) {
                if drv.send_frame(&gamma_colors, brightness, max_packets).is_err() {
                    drivers.remove(&dev.id);
                }
            }

            frame_preview.insert(
                dev.id.clone(),
                final_colors.iter().map(|&(r, g, b)| [r, g, b]).collect(),
            );
        }

        {
            let mut p = preview_colors.lock();
            *p = frame_preview.clone();
        }
        if last_emit.elapsed() >= Duration::from_millis(33) {
            let _ = app.emit("led-preview", &frame_preview);
            last_emit = Instant::now();
        }

        fps_frames += 1;
        let fps_elapsed = last_fps_emit.elapsed();
        if fps_elapsed >= Duration::from_millis(800) {
            let fps = (fps_frames as f32 / fps_elapsed.as_secs_f32()).round() as u32;
            let _ = app.emit("engine-fps", fps);
            fps_frames = 0;
            last_fps_emit = Instant::now();
        }

        let target_frame = Duration::from_millis(16);
        let took = frame_start.elapsed();
        if took < target_frame {
            thread::sleep(target_frame - took);
        }
    }
}
