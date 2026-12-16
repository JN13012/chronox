//! Domain of the page shown by a browser (spec ENRICHED_CAPTURE §4.3).
//!
//! The address bar is read through UI Automation, the URL is reduced to its
//! host in memory and dropped at once: it is never stored nor logged.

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

/// Host of an address-bar value (`github.com/x`, `https://www.a.org/p?q`),
/// lower case, without `www.`. `None` for anything that is not a web page
/// (search text, `chrome://`, `file://`, empty).
pub fn host_of(value: &str) -> Option<String> {
    let v = value.trim();
    if v.is_empty() || v.contains(char::is_whitespace) {
        return None;
    }
    let lower = v.to_lowercase();
    let rest = match lower.split_once("://") {
        Some(("http" | "https", rest)) => rest,
        Some(_) => return None,
        None => lower.as_str(),
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = host.strip_prefix("www.").unwrap_or(host);
    let name = host.split(':').next().unwrap_or("");
    let valid = (name.contains('.') || name == "localhost")
        && !name.starts_with('.')
        && !name.ends_with('.')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    valid.then(|| host.to_string())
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

    /// The raw address-bar value of a browser window. Keep it in memory only.
    fn raw_value(&self, hwnd: HWND) -> Option<String> {
        // SAFETY: COM calls; the window may vanish, every failure is `None`.
        unsafe {
            let root = self.uia.ElementFromHandle(hwnd).ok()?;
            let bar = root.FindFirst(TreeScope_Descendants, &self.edit).ok()?;
            let value = bar.GetCurrentPropertyValue(UIA_ValueValuePropertyId).ok()?;
            BSTR::try_from(&value).ok().map(|b| b.to_string())
        }
    }

    /// Host of the page shown in a browser window.
    pub fn host(&self, hwnd: HWND) -> Option<String> {
        self.raw_value(hwnd).and_then(|v| host_of(&v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts_are_extracted_and_urls_dropped() {
        assert_eq!(host_of("github.com/JN13012/chronox/pull/3").as_deref(), Some("github.com"));
        assert_eq!(host_of("https://www.Example.org/a?b#c").as_deref(), Some("example.org"));
        assert_eq!(host_of("http://user:pw@intra.local:8080/x").as_deref(), Some("intra.local:8080"));
        assert_eq!(host_of("localhost:1420").as_deref(), Some("localhost:1420"));
        assert_eq!(host_of("chrome://settings"), None);
        assert_eq!(host_of("file:///C:/x.pdf"), None);
        assert_eq!(host_of("rust borrow checker"), None);
        assert_eq!(host_of(""), None);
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
                    if reader.host(hwnd).is_some() {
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
