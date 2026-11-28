//! Whether the tray runs (user 2026-11-28: "zatvaranje traya ... trebalo bi" close the ingest). The
//! tray holds its one-copy mutex while it runs; a process of an ingest (its window, its background
//! worker) started while the tray ran ends once it is gone, whoever started it (the tray, the
//! Script's header, a form). A process started without the tray is left as it was. It only looks:
//! nothing is held or written.

pub const MODULE_ID: &str = "qnc.module.tray-presence";

/// The name of the tray's one copy (its session mutex `Local\QNC-AI-tray`).
pub const TRAY_ONE_COPY: &str = "QNC-AI-tray";

/// Whether a one copy named `name` is held in this session now; `None` where it is not known.
pub fn held(name: &str) -> Option<bool> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
        let wide: Vec<u16> = format!("Local\\{name}").encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: a look at a named mutex of this session; the name lives through the call and the
        // handle opened is closed at once.
        unsafe {
            let handle = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, wide.as_ptr());
            if handle.is_null() {
                return Some(false);
            }
            CloseHandle(handle);
            Some(true)
        }
    }
    #[cfg(not(windows))]
    {
        let _ = name;
        None
    }
}

/// The tray's presence seen by a process: whether it ran when the process started.
#[derive(Debug, Clone, Copy)]
pub struct Presence {
    name: &'static str,
    at_start: bool,
}

impl Presence {
    /// The tray's presence now, for a process starting.
    pub fn now() -> Self {
        Self::of(TRAY_ONE_COPY)
    }

    fn of(name: &'static str) -> Self {
        Self { name, at_start: held(name) == Some(true) }
    }

    /// Whether the tray ran when the process started and is gone now: the process ends.
    pub fn left(&self) -> bool {
        self.at_start && held(self.name) == Some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A process started while the one copy is held sees it leave; one started without it never.
    #[cfg(windows)]
    #[test]
    fn a_process_started_with_the_tray_sees_it_leave() {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::CreateMutexW;
        const NAME: &str = "QNC-AI-tray-presence-test";
        assert_eq!(held(NAME), Some(false));
        let without = Presence::of(NAME);
        let wide: Vec<u16> = format!("Local\\{NAME}").encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: a named mutex this test makes and closes.
        let handle = unsafe { CreateMutexW(std::ptr::null(), 1, wide.as_ptr()) };
        assert!(!handle.is_null());
        assert_eq!(held(NAME), Some(true));
        let with = Presence::of(NAME);
        assert!(!with.left() && !without.left(), "the tray runs");
        // SAFETY: the handle this test made.
        unsafe { CloseHandle(handle) };
        assert!(with.left(), "started with the tray, it is gone");
        assert!(!without.left(), "started without the tray: left as it was");
    }
}
