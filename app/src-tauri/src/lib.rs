//! Chronox desktop application: capture core, tray icon and window.
//!
//! The capture runs in its own thread, independently of the window. Closing
//! the window destroys it (and its WebView); the tray icon keeps the app alive.

mod capture;
mod privacy;
mod recorder;
mod segmenter;
mod storage;
mod timeline;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::NaiveDate;
use serde::Serialize;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, RunEvent, WebviewWindowBuilder};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

use recorder::Recorder;
use segmenter::{State, Unavailable};
use storage::Storage;
use timeline::DayView;

const MAIN_WINDOW: &str = "main";
const SAMPLE_PERIOD: Duration = Duration::from_secs(1);
/// Passed by the login entry: start in the tray, without opening the window.
const AUTOSTART_ARG: &str = "--autostart";

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct LiveStatus {
    /// "starting", "present", "locked", "displayOff", "suspended" or "unknown".
    state: String,
    exe: Option<String>,
    active: Option<bool>,
    call: Option<bool>,
    last_sample_utc_ms: Option<i64>,
    storage_error: Option<String>,
    db_path: String,
}

struct Core {
    recorder: Mutex<Recorder>,
    status: Mutex<LiveStatus>,
    stopping: AtomicBool,
}

#[tauri::command]
fn get_status(core: tauri::State<'_, Arc<Core>>) -> LiveStatus {
    core.status.lock().unwrap().clone()
}

#[tauri::command]
fn get_day(day: String, core: tauri::State<'_, Arc<Core>>) -> Result<DayView, String> {
    let date = NaiveDate::parse_from_str(&day, "%Y-%m-%d").map_err(|e| e.to_string())?;
    let (from, to) = timeline::local_day_bounds(date).ok_or("invalid local day")?;
    let rec = core.recorder.lock().unwrap();
    let segments = rec
        .storage()
        .segments_between(from, to)
        .map_err(|e| e.to_string())?;
    Ok(timeline::build_day_view(date, from, to, segments))
}

/// Whether Chronox starts with the user's session. Off until the user turns it on.
#[tauri::command]
fn get_autostart(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
fn set_autostart(enabled: bool, app: AppHandle) -> Result<bool, String> {
    let launcher = app.autolaunch();
    if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    }
    .map_err(|e| e.to_string())?;
    launcher.is_enabled().map_err(|e| e.to_string())
}

fn spawn_capture(core: Arc<Core>) {
    std::thread::Builder::new()
        .name("chronox-capture".into())
        .spawn(move || {
            let mut next = Instant::now();
            loop {
                {
                    let mut rec = core.recorder.lock().unwrap();
                    if core.stopping.load(Ordering::SeqCst) {
                        return;
                    }
                    let obs = capture::observe(capture::DEFAULT_IDLE_THRESHOLD_MS);
                    rec.observe(&obs);
                    let mut status = core.status.lock().unwrap();
                    status.last_sample_utc_ms = Some(obs.utc_ms);
                    status.storage_error = rec.last_error().map(str::to_string);
                    match obs.state {
                        State::Present(ctx) => {
                            status.state = "present".into();
                            status.exe = Some(ctx.exe);
                            status.active = Some(ctx.active);
                            status.call = Some(ctx.call);
                        }
                        State::Unavailable(reason) => {
                            status.state = match reason {
                                Unavailable::Locked => "locked",
                                Unavailable::DisplayOff => "displayOff",
                                Unavailable::Suspended => "suspended",
                                Unavailable::SessionUnknown => "unknown",
                            }
                            .into();
                            status.exe = None;
                            status.active = None;
                            status.call = None;
                        }
                    }
                }
                // Fixed schedule; after a stall (sleep), restart from now.
                next += SAMPLE_PERIOD;
                let now = Instant::now();
                if next > now {
                    std::thread::sleep(next - now);
                } else {
                    next = now;
                }
            }
        })
        .expect("failed to start the capture thread");
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == MAIN_WINDOW)
        .cloned();
    if let Some(config) = config {
        match WebviewWindowBuilder::from_config(app, &config).and_then(|b| b.build()) {
            Ok(window) => {
                let _ = window.set_focus();
            }
            Err(e) => eprintln!("chronox: cannot open window: {e}"),
        }
    }
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Ouvrir Chronox", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quitter Chronox", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;
    let mut tray = TrayIconBuilder::with_id("chronox")
        .tooltip("Chronox")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main_window(app),
            "quit" => app.exit(0),
            _ => {}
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
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        // Per-user login entry (HKCU Run on Windows), visible in Windows'
        // startup apps settings. Never enabled without the user's action.
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![AUTOSTART_ARG]),
        ))
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db_path = dir.join("chronox.db");
            let storage = Storage::open(&db_path)
                .map_err(|e| format!("cannot open {}: {e}", db_path.display()))?;
            let core = Arc::new(Core {
                recorder: Mutex::new(Recorder::new(storage)),
                status: Mutex::new(LiveStatus {
                    state: "starting".into(),
                    db_path: db_path.display().to_string(),
                    ..Default::default()
                }),
                stopping: AtomicBool::new(false),
            });
            app.manage(core.clone());
            capture::start();
            spawn_capture(core);
            build_tray(app.handle())?;
            if !std::env::args().any(|a| a == AUTOSTART_ARG) {
                show_main_window(app.handle());
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_status,
            get_day,
            get_autostart,
            set_autostart
        ])
        .build(tauri::generate_context!())
        .expect("error while building the Chronox application");

    app.run(|app, event| match event {
        // Closing the last window must not stop the capture: only "Quitter"
        // (explicit exit code) ends the application.
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        RunEvent::Exit => {
            if let Some(core) = app.try_state::<Arc<Core>>() {
                core.stopping.store(true, Ordering::SeqCst);
                core.recorder.lock().unwrap().stop();
            }
        }
        _ => {}
    });
}
