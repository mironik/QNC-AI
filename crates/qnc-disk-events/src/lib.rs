//! The system's own word that a disk or a card was put in or taken out (user 2026-12-27: "mora li tray
//! svake dvije sekunde gledati diskove, ako OS to vec radi"). It says only that something changed;
//! what is attached now its caller reads. The computer waking up counts too: a card may have been
//! changed while it slept. It touches no disk. Windows: a hidden window takes the system's broadcast.

use std::sync::mpsc::Receiver;

/// Listens while it lives.
pub struct DiskEvents {
    changes: Receiver<()>,
    #[cfg(windows)]
    window: isize,
}

impl DiskEvents {
    pub fn listen() -> Result<Self, String> {
        #[cfg(windows)]
        {
            let (window, changes) = windows_adapter::start()?;
            Ok(Self { changes, window })
        }
        #[cfg(not(windows))]
        Err("the word of a disk put in is not taken from this system yet".into())
    }

    /// Whether the disks changed since the last ask (never waits).
    pub fn changed(&self) -> bool {
        self.changes.try_iter().count() > 0
    }
}

#[cfg(windows)]
impl Drop for DiskEvents {
    fn drop(&mut self) {
        windows_adapter::stop(self.window);
    }
}

#[cfg(windows)]
mod windows_adapter {
    use std::sync::mpsc::{channel, Receiver, Sender};

    use windows_sys::Win32::Foundation::{GetLastError, HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, GetWindowLongPtrW, PostMessageW, PostQuitMessage, RegisterClassW,
        SetWindowLongPtrW, GWLP_USERDATA, MSG, WM_CLOSE, WM_DESTROY, WM_DEVICECHANGE, WM_POWERBROADCAST, WNDCLASSW, WS_POPUP,
    };

    /// `DBT_DEVNODES_CHANGED`, `DBT_DEVICEARRIVAL`, `DBT_DEVICEREMOVECOMPLETE`.
    const DISKS: [WPARAM; 3] = [0x0007, 0x8000, 0x8004];
    /// `PBT_APMRESUMEAUTOMATIC`.
    const WOKE: WPARAM = 0x0012;

    /// Whether the system's word means the disks may be others now.
    pub fn changes(message: u32, wparam: WPARAM) -> bool {
        (message == WM_DEVICECHANGE && DISKS.contains(&wparam)) || (message == WM_POWERBROADCAST && wparam == WOKE)
    }

    pub fn start() -> Result<(isize, Receiver<()>), String> {
        let (send, changes) = channel();
        let (made, window) = channel();
        std::thread::Builder::new().name("qnc-disk-events".into()).spawn(move || run(send, made)).map_err(|error| error.to_string())?;
        let window = window.recv().map_err(|_| "the thread of the disks' events ended".to_string())??;
        Ok((window, changes))
    }

    pub fn stop(window: isize) {
        // SAFETY: a post to a window of this process; to one gone it only fails.
        unsafe { PostMessageW(window as HWND, WM_CLOSE, 0, 0) };
    }

    fn run(send: Sender<()>, made: Sender<Result<isize, String>>) {
        let class: Vec<u16> = "QncDiskEvents\0".encode_utf16().collect();
        // SAFETY: the window belongs to this thread; `send` lives until its message loop ended.
        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let mut look: WNDCLASSW = std::mem::zeroed();
            look.lpfnWndProc = Some(procedure);
            look.hInstance = instance;
            look.lpszClassName = class.as_ptr();
            RegisterClassW(&look);
            // Never shown, but a window of its own: the system tells a message-only window nothing.
            let window = CreateWindowExW(0, class.as_ptr(), class.as_ptr(), WS_POPUP, 0, 0, 0, 0, std::ptr::null_mut(), std::ptr::null_mut(), instance, std::ptr::null());
            if window.is_null() {
                let _ = made.send(Err(format!("no window for the disks' events ({})", GetLastError())));
                return;
            }
            SetWindowLongPtrW(window, GWLP_USERDATA, &send as *const Sender<()> as isize);
            let _ = made.send(Ok(window as isize));
            let mut message: MSG = std::mem::zeroed();
            while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
                DispatchMessageW(&message);
            }
        }
    }

    unsafe extern "system" fn procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        match message {
            _ if changes(message, wparam) => said(window),
            WM_CLOSE => {
                DestroyWindow(window);
                return 0;
            }
            WM_DESTROY => {
                SetWindowLongPtrW(window, GWLP_USERDATA, 0);
                PostQuitMessage(0);
                return 0;
            }
            _ => return DefWindowProcW(window, message, wparam, lparam),
        }
        1
    }

    unsafe fn said(window: HWND) {
        let send = GetWindowLongPtrW(window, GWLP_USERDATA) as *const Sender<()>;
        if let Some(send) = send.as_ref() {
            let _ = send.send(());
        }
    }

    #[cfg(test)]
    pub fn tell(window: isize, wparam: WPARAM) {
        // SAFETY: as in `stop`; the call returns once the window took the message.
        unsafe { windows_sys::Win32::UI::WindowsAndMessaging::SendMessageW(window as HWND, WM_DEVICECHANGE, wparam, 0) };
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_disk_put_in_or_taken_out_is_told_and_a_question_is_not() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{WM_DEVICECHANGE, WM_POWERBROADCAST};
        for (message, word, means) in [(WM_DEVICECHANGE, 0x8000, true), (WM_DEVICECHANGE, 0x8004, true), (WM_DEVICECHANGE, 0x8001, false), (WM_POWERBROADCAST, 0x0012, true), (WM_POWERBROADCAST, 0x0004, false)] {
            assert_eq!(windows_adapter::changes(message, word), means, "{message} {word:#x}");
        }
        let events = DiskEvents::listen().unwrap();
        let _ = events.changed();
        windows_adapter::tell(events.window, 0x0007);
        assert!(events.changed());
    }
}
