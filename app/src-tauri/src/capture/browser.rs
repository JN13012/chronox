//! Domain of the page shown by a browser (spec ENRICHED_CAPTURE §4.3).
//!
//! The address bar is read through UI Automation. The value stays in memory:
//! the capture reduces it to a host and a matched site, then drops it.

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationCondition, TreeScope_Descendants, UIA_ControlTypePropertyId,
    UIA_EditControlTypeId, UIA_ValueValuePropertyId,
};
use windows::core::BSTR;

/// Browsers whose address bar is read.
pub const BROWSERS: [&str; 4] = ["chrome.exe", "msedge.exe", "brave.exe", "firefox.exe"];

pub fn is_browser(exe: &str) -> bool {
    BROWSERS.iter().any(|b| b.eq_ignore_ascii_case(exe))
}

/// Reads address bars. Create it on the thread that uses it (COM).
pub struct AddressBarReader {
    uia: IUIAutomation,
    edit: IUIAutomationCondition,
}

impl AddressBarReader {
    /// COM must be initialized on this thread.
    pub fn new() -> windows::core::Result<Self> {
        // SAFETY: COM calls on interfaces owned by this struct.
        unsafe {
            let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            let edit = uia.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_EditControlTypeId.0))?;
            Ok(Self { uia, edit })
        }
    }

    /// The address-bar value of a browser window. Keep it in memory only.
    pub fn address(&self, hwnd: HWND) -> Option<String> {
        // SAFETY: COM calls; the window may vanish, every failure is `None`.
        unsafe {
            let root = self.uia.ElementFromHandle(hwnd).ok()?;
            let bar = root.FindFirst(TreeScope_Descendants, &self.edit).ok()?;
            let value = bar.GetCurrentPropertyValue(UIA_ValueValuePropertyId).ok()?;
            BSTR::try_from(&value).ok().map(|b| b.to_string())
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browsers_are_known() {
        assert!(is_browser("Chrome.exe") && !is_browser("Code.exe"));
    }

    /// Manual probe on the browsers open on this computer:
    /// `cargo test probe_address_bars -- --ignored --nocapture`.
    /// Prints only timings and whether a host was found, never the host.
    #[test]
    #[ignore]
    fn probe_address_bars() {
        use std::time::Instant;
        use windows::Win32::Foundation::LPARAM;
        use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
        use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowTextLengthW, IsWindowVisible};
        use windows::core::BOOL;

        unsafe extern "system" fn collect(hwnd: HWND, list: LPARAM) -> BOOL {
            let list = unsafe { &mut *(list.0 as *mut Vec<HWND>) };
            if unsafe { IsWindowVisible(hwnd).as_bool() && GetWindowTextLengthW(hwnd) > 0 } {
                list.push(hwnd);
            }
            BOOL(1)
        }

        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let mut windows: Vec<HWND> = Vec::new();
            let _ = EnumWindows(Some(collect), LPARAM(&mut windows as *mut _ as isize));
            let reader = AddressBarReader::new().expect("UI Automation unavailable");
            for hwnd in windows {
                let exe = super::super::windows::exe_name(hwnd);
                if !is_browser(&exe) {
                    continue;
                }
                let mut times = Vec::new();
                let mut found = 0;
                for _ in 0..10 {
                    let t = Instant::now();
                    if reader.address(hwnd).and_then(|a| crate::projects::host_of(&a)).is_some() {
                        found += 1;
                    }
                    times.push(t.elapsed().as_secs_f64() * 1000.0);
                }
                times.sort_by(|a, b| a.partial_cmp(b).unwrap());
                println!(
                    "{exe}: host found {found}/10, first {:.1} ms, median {:.1} ms, max {:.1} ms",
                    times[0].max(0.0),
                    times[5],
                    times[9]
                );
            }
        }
    }
}
