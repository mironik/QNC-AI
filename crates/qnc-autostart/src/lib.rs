//! Whether a program of QNC starts when this user signs in to the system (user 2026-12-27: the tray
//! did not run until it was started by hand, so a card was not imported). Set only when the user
//! says so in Settings. Windows: the user's own `Run` list; no rights of an administrator.

use std::path::Path;

/// Whether `program` is the one started under `name`.
pub fn on(name: &str, program: &Path) -> Result<bool, String> {
    Ok(system::read(system::RUN, name)?.is_some_and(|line| line.eq_ignore_ascii_case(&command(program))))
}

/// Starts `program` with the system from now on, or no more.
pub fn set(name: &str, program: &Path, on: bool) -> Result<(), String> {
    if !on {
        return system::write(system::RUN, name, None);
    }
    if !program.is_file() {
        return Err(format!("{} is not there", program.display()));
    }
    system::write(system::RUN, name, Some(&command(program)))
}

fn command(program: &Path) -> String {
    format!("\"{}\"", program.display())
}

#[cfg(windows)]
mod system {
    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ};

    pub const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn said(code: u32) -> String {
        std::io::Error::from_raw_os_error(code as i32).to_string()
    }

    pub fn read(key: &str, name: &str) -> Result<Option<String>, String> {
        let (key, name) = (wide(key), wide(name));
        let mut text = vec![0u16; 2048];
        let mut bytes = (text.len() * 2) as u32;
        // SAFETY: the names are zero-terminated and the buffer lives through the call.
        match unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), text.as_mut_ptr().cast(), &mut bytes) } {
            ERROR_SUCCESS => Ok(Some(String::from_utf16_lossy(&text[..text.iter().position(|unit| *unit == 0).unwrap_or(0)]))),
            ERROR_FILE_NOT_FOUND => Ok(None),
            code => Err(said(code)),
        }
    }

    pub fn write(key: &str, name: &str, value: Option<&str>) -> Result<(), String> {
        let (key, name) = (wide(key), wide(name));
        // SAFETY: as above; the value lives through the call.
        let code = unsafe {
            match value.map(wide) {
                Some(value) => RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), REG_SZ, value.as_ptr().cast(), (value.len() * 2) as u32),
                None => RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()),
            }
        };
        match code {
            ERROR_SUCCESS => Ok(()),
            ERROR_FILE_NOT_FOUND if value.is_none() => Ok(()),
            code => Err(said(code)),
        }
    }

    #[cfg(test)]
    pub fn forget(key: &str) {
        let key = wide(key);
        // SAFETY: the test's own key.
        unsafe { windows_sys::Win32::System::Registry::RegDeleteKeyW(HKEY_CURRENT_USER, key.as_ptr()) };
    }
}

#[cfg(not(windows))]
mod system {
    pub const RUN: &str = "";
    pub fn read(_: &str, _: &str) -> Result<Option<String>, String> {
        Ok(None)
    }
    pub fn write(_: &str, _: &str, _: Option<&str>) -> Result<(), String> {
        Err("starting with this system is not made yet".into())
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// In a key of the test's own, never in the list the system starts.
    #[test]
    fn a_line_is_kept_read_back_and_taken_away() {
        let key = format!("Software\\QNC-AI-test-{}", std::process::id());
        let line = command(Path::new("C:\\A folder\\tray.exe"));
        system::write(&key, "tray", Some(&line)).unwrap();
        assert_eq!(system::read(&key, "tray").unwrap().as_deref(), Some("\"C:\\A folder\\tray.exe\""));
        system::write(&key, "tray", None).unwrap();
        assert_eq!(system::read(&key, "tray").unwrap(), None);
        system::write(&key, "tray", None).unwrap();
        system::forget(&key);
        assert!(set("QNC-AI-test", Path::new("C:\\no\\such.exe"), true).is_err(), "a program that is not there is never started");
    }
}
