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
use chrono::Local;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, RunEvent, WebviewWindowBuilder};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

use privacy::{PauseChoice, PrivacySettings};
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
    /// Excluded application or private mode: no application shown.
    private: Option<bool>,
    /// Private mode end, when a pause is running.
    paused_until_utc_ms: Option<i64>,
    last_sample_utc_ms: Option<i64>,
    storage_error: Option<String>,
    db_path: String,
}

struct Core {
    recorder: Mutex<Recorder>,
    status: Mutex<LiveStatus>,
    /// Lock order: privacy before recorder, never the other way round.
    privacy: Mutex<PrivacySettings>,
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

#[tauri::command]
fn get_privacy(core: tauri::State<'_, Arc<Core>>) -> PrivacySettings {
    core.privacy.lock().unwrap().clone()
}

/// Updates the privacy settings and stores them before they apply.
fn update_privacy(
    core: &Core,
    change: impl FnOnce(&mut PrivacySettings),
) -> Result<PrivacySettings, String> {
    let mut privacy = core.privacy.lock().unwrap();
    let mut next = privacy.clone();
    change(&mut next);
    next.save(core.recorder.lock().unwrap().storage())
        .map_err(|e| e.to_string())?;
    *privacy = next.clone();
    Ok(next)
}

#[tauri::command]
fn set_excluded_apps(
    apps: Vec<String>,
    core: tauri::State<'_, Arc<Core>>,
) -> Result<PrivacySettings, String> {
    update_privacy(&core, |p| p.set_excluded_apps(&apps))
}

/// `choice`: "15m", "1h" or "tomorrow".
#[tauri::command]
fn pause_capture(
    choice: String,
    core: tauri::State<'_, Arc<Core>>,
) -> Result<PrivacySettings, String> {
    let choice = PauseChoice::parse(&choice).ok_or("unknown pause duration")?;
    pause(&core, Some(choice))
}

#[tauri::command]
fn resume_capture(core: tauri::State<'_, Arc<Core>>) -> Result<PrivacySettings, String> {
    pause(&core, None)
}

fn pause(core: &Core, choice: Option<PauseChoice>) -> Result<PrivacySettings, String> {
    let until = choice.map(|c| c.until_utc_ms(Local::now()));
    update_privacy(core, |p| p.paused_until_utc_ms = until)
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
                    let privacy = core.privacy.lock().unwrap().clone();
                    let mut rec = core.recorder.lock().unwrap();
                    if core.stopping.load(Ordering::SeqCst) {
                        return;
                    }
                    let mut obs = capture::observe(capture::DEFAULT_IDLE_THRESHOLD_MS);
                    // Exclusions apply before anything reaches the segmenter.
                    obs.state = privacy.apply(obs.state, obs.utc_ms);
                    rec.observe(&obs);
                    let mut status = core.status.lock().unwrap();
                    status.last_sample_utc_ms = Some(obs.utc_ms);
                    status.storage_error = rec.last_error().map(str::to_string);
                    status.paused_until_utc_ms = privacy
                        .paused_until_utc_ms
                        .filter(|_| privacy.is_paused(obs.utc_ms));
                    match obs.state {
                        State::Present(ctx) => {
                            status.state = "present".into();
                            status.exe = (!ctx.private).then_some(ctx.exe);
                            status.active = Some(ctx.active);
                            status.call = Some(ctx.call);
                            status.private = Some(ctx.private);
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
                            status.private = None;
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
    let private_menu = Submenu::with_items(
        app,
        "Mode privé",
        true,
        &[
            &MenuItem::with_id(app, "pause:15m", "Pause 15 min", true, None::<&str>)?,
            &MenuItem::with_id(app, "pause:1h", "Pause 1 h", true, None::<&str>)?,
            &MenuItem::with_id(app, "pause:tomorrow", "Pause jusqu'à demain", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "resume", "Reprendre la capture", true, None::<&str>)?,
        ],
    )?;
    let quit = MenuItem::with_id(app, "quit", "Quitter Chronox", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[&open, &private_menu, &PredefinedMenuItem::separator(app)?, &quit],
    )?;
    let mut tray = TrayIconBuilder::with_id("chronox")
        .tooltip("Chronox")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main_window(app),
            "quit" => app.exit(0),
            id => {
                let choice = match id {
                    "resume" => None,
                    _ => match id.strip_prefix("pause:").and_then(PauseChoice::parse) {
                        Some(c) => Some(c),
                        None => return,
                    },
                };
                if let Some(core) = app.try_state::<Arc<Core>>()
                    && let Err(e) = pause(&core, choice)
                {
                    eprintln!("chronox: cannot change private mode: {e}");
                }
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
            let privacy = PrivacySettings::load(&storage)
                .map_err(|e| format!("cannot read settings: {e}"))?;
            let core = Arc::new(Core {
                privacy: Mutex::new(privacy),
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
            set_autostart,
            get_privacy,
            set_excluded_apps,
            pause_capture,
            resume_capture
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
