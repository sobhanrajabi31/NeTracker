#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod config;
mod engine;
mod platform;
mod storage;
mod tray;

use config::Config;
use engine::{Engine, Snapshot};

use std::sync::Mutex;

use tauri::{
    AppHandle,
    Manager,
    State,
    WindowEvent,
};

use tauri_plugin_autostart::ManagerExt;

struct AppState {
    config: Mutex<Config>,
    engine: Mutex<Engine>,
    tray_available: bool,
}

#[tauri::command]
fn get_snapshot(
    state: State<'_, AppState>,
) -> Result<Snapshot, String> {
    let engine = state.engine
        .lock()
        .map_err(|e| e.to_string())?;

    Ok(engine.snapshot())
}

#[tauri::command]
fn get_config(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Config, String> {
    let mut config = state.config
        .lock()
        .map_err(|e| e.to_string())?
        .clone();

    if let Ok(enabled) = app.autolaunch().is_enabled() {
        config.start_with_system = enabled;
    }

    Ok(config)
}

#[tauri::command]
fn save_config(
    app: AppHandle,
    state: State<'_, AppState>,
    mut config: Config,
) -> Result<Config, String> {
    config.validate();

    if !state.tray_available {
        config.close_to_tray = false;
        config.start_minimized = false;
    }

    let mut current = state.config
        .lock()
        .map_err(|e| e.to_string())?;

    let startup = app.autolaunch();

    let actual = startup.is_enabled()
        .unwrap_or(current.start_with_system);

    if config.start_with_system != actual {
        if config.start_with_system {
            startup.enable()
                .map_err(|e| e.to_string())?;
        } else {
            startup.disable()
                .map_err(|e| e.to_string())?;
        }
    }

    storage::save("config.json", &config)?;

    *current = config.clone();

    Ok(config)
}

#[tauri::command]
fn reset_statistics(
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.engine
        .lock()
        .map_err(|e| e.to_string())?
        .reset()
}

#[tauri::command]
fn tray_available(
    state: State<'_, AppState>,
) -> bool {
    state.tray_available
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

fn main() {
    let app = tauri::Builder::default()

        .plugin(
            tauri_plugin_single_instance::init(
                |app, _, _| {
                    if let Some(window) =
                        app.get_webview_window("main")
                    {
                        let _ = window.show();
                        let _ = window.unminimize();
                        let _ = window.set_focus();
                    }
                },
            ),
        )

        .plugin(
            tauri_plugin_autostart::init(
                tauri_plugin_autostart::MacosLauncher::AppleScript,
                Some(vec!["--autostart"]),
            ),
        )

        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            get_config,
            save_config,
            reset_statistics,
            tray_available,
            quit_app,
        ])

        .setup(|app| {
            let mut config =
                storage::load::<Config>("config.json")
                    .unwrap_or_default();

            config.validate();

            let tray_available = match tray::setup(app) {
                Ok(()) => true,
                Err(error) => {
                    eprintln!("Tray unavailable: {}", error);
                    false
                }
            };

            if !tray_available {
                config.close_to_tray = false;
                config.start_minimized = false;
            }

            let engine = Engine::start()
                .map_err(std::io::Error::other)?;

            let autostart = std::env::args()
                .any(|arg| arg == "--autostart");

            let hide_at_start =
                autostart &&
                config.start_minimized &&
                tray_available;

            app.manage(AppState {
                config: Mutex::new(config),
                engine: Mutex::new(engine),
                tray_available,
            });

            if !hide_at_start {
                if let Some(window) =
                    app.get_webview_window("main")
                {
                    window.show()?;
                }
            }

            Ok(())
        })

        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested {
                api,
                ..
            } = event {
                let Some(state) =
                    window.try_state::<AppState>()
                else {
                    return;
                };

                let hide = state.config
                    .lock()
                    .map(|config| {
                        config.close_to_tray &&
                        state.tray_available
                    })
                    .unwrap_or(false);

                if hide {
                    api.prevent_close();

                    let _ = window.hide();
                } else {
                    api.prevent_close();

                    window.app_handle().exit(0);
                }
            }
        })

        .build(tauri::generate_context!())
        .expect("Unable to build Netracker");

    app.run(|handle, event| {
        if let tauri::RunEvent::Exit = event {
            if let Some(state) =
                handle.try_state::<AppState>()
            {
                if let Ok(mut engine) =
                    state.engine.lock()
                {
                    engine.stop();
                }
            }
        }
    });
}
