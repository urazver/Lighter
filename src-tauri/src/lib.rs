mod audio;
mod capture;
mod devices;
mod engine;
mod models;
mod storage;

use engine::EngineState;
use models::{
    default_sides_for_count, generate_led_points, generate_led_points_detailed, AppStateConfig,
    DiscoveredDevice, LedPoint, MonitorInfo, SideCounts,
};
use std::sync::atomic::Ordering;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;

#[tauri::command]
fn get_app_state(state: State<EngineState>) -> AppStateConfig {
    state.config.lock().clone()
}

#[tauri::command]
fn update_app_state(
    app: AppHandle,
    state: State<EngineState>,
    new_state: AppStateConfig,
) -> AppStateConfig {
    {
        let mut cfg = state.config.lock();
        *cfg = new_state.clone();
    }
    storage::save_config(&app, &new_state);
    refresh_tray_menu(&app, &new_state);
    new_state
}

#[tauri::command]
fn set_autostart(app: AppHandle, state: State<EngineState>, enabled: bool) -> Result<bool, String> {
    let autostart = app.autolaunch();
    if enabled {
        autostart.enable().map_err(|e| e.to_string())?;
    } else {
        autostart.disable().map_err(|e| e.to_string())?;
    }
    let mut cfg = state.config.lock();
    cfg.settings.autostart = enabled;
    storage::save_config(&app, &cfg);
    Ok(enabled)
}

#[tauri::command]
fn scan_devices_cmd() -> Vec<DiscoveredDevice> {
    devices::scan_devices()
}

#[tauri::command]
fn check_openrgb_status_cmd() -> bool {
    devices::openrgb_sdk::is_openrgb_running()
}

#[tauri::command]
fn test_device_cmd(state: State<EngineState>, protocol: String, path: String) -> Result<(), String> {
    state.paused_for_test.store(true, Ordering::Relaxed);
    let res = devices::test_device_orange(&protocol, &path);
    state.paused_for_test.store(false, Ordering::Relaxed);
    res
}

#[tauri::command]
fn get_monitors_cmd() -> Vec<MonitorInfo> {
    capture::get_monitors()
}

#[tauri::command]
fn generate_led_layout_cmd(count: usize, preset: String) -> Vec<LedPoint> {
    generate_led_points(count, &preset)
}

#[tauri::command]
fn generate_led_layout_detailed_cmd(
    sides: SideCounts,
    preset: String,
    start_corner: String,
    direction: String,
) -> Vec<LedPoint> {
    generate_led_points_detailed(&sides, &preset, &start_corner, &direction)
}

#[tauri::command]
fn default_sides_cmd(count: usize, preset: String) -> SideCounts {
    default_sides_for_count(count, &preset)
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

fn build_tray_menu(app: &AppHandle, cfg: &AppStateConfig) -> tauri::Result<Menu<tauri::Wry>> {
    let is_ru = cfg.settings.language != "en";
    let show_item = MenuItem::with_id(
        app,
        "tray_show",
        if is_ru { "Открыть RAPID AOURUS" } else { "Open RAPID AOURUS" },
        true,
        None::<&str>,
    )?;
    let power_item = MenuItem::with_id(
        app,
        "tray_power",
        if is_ru {
            if cfg.global_mode.power { "Выключить подсветку" } else { "Включить подсветку" }
        } else if cfg.global_mode.power {
            "Turn Off Lighting"
        } else {
            "Turn On Lighting"
        },
        cfg.has_device,
        None::<&str>,
    )?;

    let mut profile_items: Vec<MenuItem<tauri::Wry>> = Vec::new();
    for p in &cfg.profiles {
        let active_mark = if cfg.active_profile_id.as_deref() == Some(&p.id) {
            "● "
        } else {
            ""
        };
        profile_items.push(MenuItem::with_id(
            app,
            format!("profile:{}", p.id),
            format!("{}{}", active_mark, p.name),
            true,
            None::<&str>,
        )?);
    }

    let quit_item = MenuItem::with_id(
        app,
        "tray_quit",
        if is_ru { "Выход" } else { "Quit" },
        true,
        None::<&str>,
    )?;

    let menu = Menu::new(app)?;
    menu.append(&show_item)?;
    menu.append(&power_item)?;

    if !profile_items.is_empty() {
        let sub = Submenu::new(
            app,
            if is_ru { "Профили" } else { "Profiles" },
            true,
        )?;
        for item in &profile_items {
            sub.append(item)?;
        }
        menu.append(&sub)?;
    }

    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&quit_item)?;
    Ok(menu)
}

fn refresh_tray_menu(app: &AppHandle, cfg: &AppStateConfig) {
    if let Some(tray) = app.tray_by_id("main-tray") {
        if let Ok(menu) = build_tray_menu(app, cfg) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(|app| {
            let handle = app.handle().clone();
            let initial_cfg = storage::load_config(&handle);
            let tray_menu = build_tray_menu(&handle, &initial_cfg)?;

            let mut tray_builder = TrayIconBuilder::with_id("main-tray")
                .menu(&tray_menu)
                .tooltip("RAPID AOURUS")
                .on_menu_event(|app, event| {
                    let id = event.id().as_ref();
                    if id == "tray_show" {
                        show_main_window(app);
                    } else if id == "tray_quit" {
                        app.exit(0);
                    } else if id == "tray_power" {
                        let state = app.state::<EngineState>();
                        let updated = {
                            let mut cfg = state.config.lock();
                            let new_power = !cfg.global_mode.power;
                            cfg.global_mode.power = new_power;
                            for d in &mut cfg.devices {
                                d.mode_config.power = new_power;
                            }
                            storage::save_config(app, &cfg);
                            cfg.clone()
                        };
                        refresh_tray_menu(app, &updated);
                        let _ = app.emit("state-updated", &updated);
                    } else if let Some(prof_id) = id.strip_prefix("profile:") {
                        let state = app.state::<EngineState>();
                        let updated = {
                            let mut cfg = state.config.lock();
                            if let Some(prof) = cfg.profiles.iter().find(|p| p.id == prof_id).cloned() {
                                cfg.control_all = prof.control_all;
                                cfg.global_mode = prof.global_mode;
                                cfg.devices = prof.devices;
                                cfg.active_profile_id = Some(prof.id);
                                storage::save_config(app, &cfg);
                            }
                            cfg.clone()
                        };
                        refresh_tray_menu(app, &updated);
                        let _ = app.emit("state-updated", &updated);
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            tray_builder.build(app)?;

            let engine_state = EngineState::start(handle, initial_cfg);
            app.manage(engine_state);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let state = window.app_handle().state::<EngineState>();
                let minimize = state.config.lock().settings.minimize_to_tray;
                if minimize {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_app_state,
            update_app_state,
            set_autostart,
            scan_devices_cmd,
            check_openrgb_status_cmd,
            test_device_cmd,
            get_monitors_cmd,
            generate_led_layout_cmd,
            generate_led_layout_detailed_cmd,
            default_sides_cmd
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
