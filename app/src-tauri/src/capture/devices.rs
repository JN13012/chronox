//! Microphone and camera use, read from the Windows privacy registry.
//!
//! Windows records, per application, when it last started and stopped using
//! the microphone or camera; a stop time of 0 means "in use now". Only this
//! yes/no state is read: never audio, video or the application's data.

use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};

const CONSENT_STORE: &str = r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore";

/// True when any application currently uses the microphone or the camera.
pub fn call_in_progress() -> bool {
    ["microphone", "webcam"].iter().any(|device| device_in_use(device))
}

fn device_in_use(device: &str) -> bool {
    let Ok(root) = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(format!(r"{CONSENT_STORE}\{device}"), KEY_READ)
    else {
        return false;
    };
    // Store apps are direct subkeys; desktop apps sit under "NonPackaged".
    any_subkey_in_use(&root)
        || root
            .open_subkey_with_flags("NonPackaged", KEY_READ)
            .map(|k| any_subkey_in_use(&k))
            .unwrap_or(false)
}

fn any_subkey_in_use(parent: &RegKey) -> bool {
    parent.enum_keys().flatten().any(|name| {
        parent
            .open_subkey_with_flags(&name, KEY_READ)
            .map(|app| in_use(&app))
            .unwrap_or(false)
    })
}

fn in_use(app: &RegKey) -> bool {
    let start: u64 = app.get_value("LastUsedTimeStart").unwrap_or(0);
    let stop: u64 = app.get_value("LastUsedTimeStop").unwrap_or(1);
    start > 0 && stop == 0
}
