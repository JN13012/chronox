//! Start with the user's session.
//!
//! Windows: a Task Scheduler task with a logon trigger limited to the current
//! user. Unlike the `Run` registry entry, it is not held back by Windows'
//! startup delay (measured: 3 min 36 s on 16/12/2026), and it needs no
//! administrator rights. Off until the user turns it on.

/// Argument passed by the session start: tray only, no window.
pub const AUTOSTART_ARG: &str = "--autostart";

#[cfg(windows)]
pub use self::windows_impl::{disable, enable, is_enabled, migrate_run_entry};

#[cfg(not(windows))]
mod other {
    pub fn is_enabled() -> Result<bool, String> {
        Ok(false)
    }
    pub fn enable() -> Result<(), String> {
        Err("start with the session is not available on this system yet".into())
    }
    pub fn disable() -> Result<(), String> {
        Ok(())
    }
    pub fn migrate_run_entry() {}
}
#[cfg(not(windows))]
pub use self::other::{disable, enable, is_enabled, migrate_run_entry};

/// Escapes text for an XML element.
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Task definition: logon of this user only, normal priority, no time limit,
/// runs on battery, one instance.
fn task_xml(user: &str, exe: &str) -> String {
    let user = xml_escape(user);
    let exe = xml_escape(exe);
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Description>Lance Chronox à l'ouverture de session. Réglé par la case « Lancer au démarrage de Windows » de Chronox.</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
      <UserId>{user}</UserId>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>{user}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>5</Priority>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{exe}</Command>
      <Arguments>{arg}</Arguments>
    </Exec>
  </Actions>
</Task>"#,
        arg = AUTOSTART_ARG
    )
}

#[cfg(windows)]
mod windows_impl {
    use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
        CoUninitialize,
    };
    use windows::Win32::System::TaskScheduler::{
        ITaskFolder, ITaskService, TASK_CREATE_OR_UPDATE, TASK_LOGON_INTERACTIVE_TOKEN,
        TaskScheduler,
    };
    use windows::Win32::System::Variant::VARIANT;
    use windows::core::BSTR;
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE};

    const TASK_NAME: &str = "Chronox";
    /// Previous mechanism (tauri-plugin-autostart), replaced by the task.
    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const APPROVED_KEY: &str =
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    const RUN_VALUE: &str = "Chronox";

    /// Runs Task Scheduler calls on a short-lived thread of its own, so the
    /// COM apartment of the calling thread (the UI thread is STA) never matters.
    fn with_root<T: Send + 'static>(
        f: impl FnOnce(&ITaskFolder) -> windows::core::Result<T> + Send + 'static,
    ) -> Result<T, String> {
        std::thread::spawn(move || unsafe {
            let init = CoInitializeEx(None, COINIT_MULTITHREADED);
            if init.is_err() && init != RPC_E_CHANGED_MODE {
                return Err(init.into());
            }
            let result = (|| {
                let service: ITaskService =
                    CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
                let none = VARIANT::default();
                service.Connect(&none, &none, &none, &none)?;
                let root = service.GetFolder(&BSTR::from("\\"))?;
                f(&root)
            })();
            if init.is_ok() {
                CoUninitialize();
            }
            result
        })
        .join()
        .map_err(|_| "task scheduler thread panicked".to_string())?
        .map_err(|e: windows::core::Error| e.message())
    }

    fn current_user() -> Result<String, String> {
        let user = std::env::var("USERNAME").map_err(|_| "USERNAME is not set")?;
        Ok(match std::env::var("USERDOMAIN") {
            Ok(domain) if !domain.is_empty() => format!("{domain}\\{user}"),
            _ => user,
        })
    }

    pub fn is_enabled() -> Result<bool, String> {
        with_root(|root| unsafe {
            match root.GetTask(&BSTR::from(TASK_NAME)) {
                Ok(task) => Ok(task.Enabled()?.as_bool()),
                // Not found: off.
                Err(_) => Ok(false),
            }
        })
    }

    /// Creates or updates the task for the running executable.
    pub fn enable() -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let xml = super::task_xml(&current_user()?, &exe.display().to_string());
        with_root(move |root| unsafe {
            let none = VARIANT::default();
            root.RegisterTask(
                &BSTR::from(TASK_NAME),
                &BSTR::from(xml),
                TASK_CREATE_OR_UPDATE.0,
                &none,
                &none,
                TASK_LOGON_INTERACTIVE_TOKEN,
                &none,
            )
            .map(|_| ())
        })
    }

    pub fn disable() -> Result<(), String> {
        with_root(|root| unsafe {
            match root.DeleteTask(&BSTR::from(TASK_NAME), 0) {
                Ok(()) => Ok(()),
                // Already absent.
                Err(e) if e.code().0 as u32 == 0x8007_0002 => Ok(()),
                Err(e) => Err(e),
            }
        })
    }

    /// Replaces the former `Run` entry by the task, keeping the user's choice;
    /// keeps an enabled task pointing at the running executable.
    pub fn migrate_run_entry() {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let had_run_entry = hkcu
            .open_subkey_with_flags(RUN_KEY, KEY_READ)
            .and_then(|k| k.get_value::<String, _>(RUN_VALUE))
            .is_ok();
        if had_run_entry {
            // StartupApproved: first byte 2 (or no value) = allowed, 3 = disabled.
            let allowed = hkcu
                .open_subkey_with_flags(APPROVED_KEY, KEY_READ)
                .and_then(|k| k.get_raw_value(RUN_VALUE))
                .map(|v| v.bytes.first().is_none_or(|b| b & 1 == 0))
                .unwrap_or(true);
            let migrated = if allowed { enable() } else { Ok(()) };
            match migrated {
                Ok(()) => {
                    for key in [RUN_KEY, APPROVED_KEY] {
                        if let Ok(k) = hkcu.open_subkey_with_flags(key, KEY_SET_VALUE) {
                            let _ = k.delete_value(RUN_VALUE);
                        }
                    }
                }
                Err(e) => eprintln!("chronox: cannot migrate start with session: {e}"),
            }
        } else if is_enabled().unwrap_or(false)
            && let Err(e) = enable()
        {
            eprintln!("chronox: cannot refresh start with session: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_targets_this_user_with_escaped_values() {
        let xml = task_xml(r"PC\Ana & Co", r"C:\Apps <x>\chronox.exe");
        assert!(xml.contains(r"<UserId>PC\Ana &amp; Co</UserId>"));
        assert_eq!(xml.matches("<UserId>").count(), 2);
        assert!(xml.contains(r"<Command>C:\Apps &lt;x&gt;\chronox.exe</Command>"));
        assert!(xml.contains("<Arguments>--autostart</Arguments>"));
        assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
        assert!(xml.contains("<RunLevel>LeastPrivilege</RunLevel>"));
    }
}
