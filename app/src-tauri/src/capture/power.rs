//! Windows power notifications: suspend, resume and display state.
//!
//! A hidden top-level window (never shown) receives `WM_POWERBROADCAST`;
//! broadcasts do not reach message-only windows. The capture loop reads the
//! resulting flags every second (decision 002: screen off and modern standby
//! stop the measurement immediately).

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{POWERBROADCAST_SETTING, RegisterPowerSettingNotification};
use windows::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DEVICE_NOTIFY_WINDOW_HANDLE, DefWindowProcW, DispatchMessageW, GetMessageW,
    MSG, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND, PBT_APMSUSPEND, PBT_POWERSETTINGCHANGE,
    RegisterClassW, WINDOW_EX_STYLE, WINDOW_STYLE, WM_POWERBROADCAST, WNDCLASSW,
};
use windows::core::w;

static DISPLAY_OFF: AtomicBool = AtomicBool::new(false);
static SUSPENDED: AtomicBool = AtomicBool::new(false);

pub fn display_off() -> bool {
    DISPLAY_OFF.load(Ordering::SeqCst)
}

pub fn suspended() -> bool {
    SUSPENDED.load(Ordering::SeqCst)
}

/// Starts the notification thread. Errors are reported, never guessed around:
/// without notifications the capture still stops on lock and on suspend
/// (clock checks), as in the prototype.
pub fn start() {
    let spawned = std::thread::Builder::new()
        .name("chronox-power".into())
        .spawn(|| {
            // SAFETY: Win32 window creation and message loop on this thread.
            if let Err(e) = unsafe { run() } {
                eprintln!("chronox: power notifications unavailable: {e}");
            }
        });
    if let Err(e) = spawned {
        eprintln!("chronox: cannot start the power thread: {e}");
    }
}

unsafe fn run() -> windows::core::Result<()> {
    let instance = unsafe { GetModuleHandleW(None)? };
    let class = w!("ChronoxPowerWatch");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(wndproc),
        hInstance: instance.into(),
        lpszClassName: class,
        ..Default::default()
    };
    if unsafe { RegisterClassW(&wc) } == 0 {
        return Err(windows::core::Error::from_win32());
    }
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            w!("Chronox power"),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            None,
        )?
    };
    // The first notification reports the current display state.
    unsafe {
        RegisterPowerSettingNotification(
            HANDLE(hwnd.0),
            &GUID_CONSOLE_DISPLAY_STATE,
            DEVICE_NOTIFY_WINDOW_HANDLE,
        )?
    };
    let mut msg = MSG::default();
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
        unsafe { DispatchMessageW(&msg) };
    }
    Ok(())
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_POWERBROADCAST {
        match wparam.0 as u32 {
            PBT_APMSUSPEND => SUSPENDED.store(true, Ordering::SeqCst),
            PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND => SUSPENDED.store(false, Ordering::SeqCst),
            PBT_POWERSETTINGCHANGE if lparam.0 != 0 => {
                // SAFETY: for PBT_POWERSETTINGCHANGE, lparam points to a
                // POWERBROADCAST_SETTING followed by DataLength bytes.
                let setting = unsafe { &*(lparam.0 as *const POWERBROADCAST_SETTING) };
                if setting.PowerSetting == GUID_CONSOLE_DISPLAY_STATE && setting.DataLength >= 4 {
                    let state = unsafe { std::ptr::read_unaligned(setting.Data.as_ptr() as *const u32) };
                    // 0 off, 1 on, 2 dimmed (still in use).
                    DISPLAY_OFF.store(state == 0, Ordering::SeqCst);
                    if state != 0 {
                        // A lit display means the machine is awake.
                        SUSPENDED.store(false, Ordering::SeqCst);
                    }
                }
            }
            _ => {}
        }
        return LRESULT(1);
    }
    // SAFETY: default handling for every other message.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
