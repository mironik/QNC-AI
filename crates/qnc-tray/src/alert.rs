//! The error overlay of the Windows adapter (user 2026-11-11: "bolje da se na sredini ekrana pojavi
//! error info overlay"): a window of its own in the middle of the screen, above every window, in
//! QNC's colours (the dark surface and a red band; a notice has a green band and closes itself), with an OK button. It is shown without being
//! activated: a program in the tray may not bring a window to the front (Windows showed its own
//! message box minimised), but a topmost window that does not take the keyboard is shown at once.

use crate::look::{colour, size};
use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect, FrameRect, InvalidateRect, SelectObject, SetBkMode,
    SetTextColor, DT_CENTER, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, FW_BOLD, FW_NORMAL, PAINTSTRUCT, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, GetSystemMetrics, GetWindowLongPtrW, LoadCursorW,
    PostMessageW, PostQuitMessage, RegisterClassW, WM_CLOSE, SetTimer, SetWindowLongPtrW, ShowWindow, WM_TIMER, TranslateMessage, GWLP_USERDATA, IDC_ARROW, MSG, SM_CXSCREEN,
    SM_CYSCREEN, SW_SHOWNOACTIVATE, WM_DESTROY, WM_LBUTTONUP, WM_MOUSEMOVE, WM_PAINT, WNDCLASSW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};


/// A colour as the system takes it; the colours are the one look's (`look.rs`).
fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    u32::from(r) | (u32::from(g) << 8) | (u32::from(b) << 16)
}

struct Alert {
    title: Vec<u16>,
    text: Vec<u16>,
    ok: Vec<u16>,
    /// Green for a notice, red for an error.
    band: (u8, u8, u8),
    hover: bool,
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn button() -> RECT {
    RECT { left: size("notice_width") - size("notice_margin") - size("notice_button_width"), top: size("notice_height") - size("notice_margin") - size("notice_button_height"), right: size("notice_width") - size("notice_margin"), bottom: size("notice_height") - size("notice_margin") }
}

/// The overlays shown now, by the key their caller gave (one per key).
static SHOWN: std::sync::Mutex<Vec<(String, isize)>> = std::sync::Mutex::new(Vec::new());

/// Shows the overlay of `key` on its own thread (the caller goes on); OK closes it, and so does
/// `close(key)`. An overlay of the same key shown before is closed first.
pub(crate) fn show(key: &str, title: &str, text: &str, ok: &str) {
    shown(key, title, text, ok, colour("danger"), None);
}

/// A notice: the overlay with a green band that closes itself after `close_after` (or on OK).
pub(crate) fn info(key: &str, title: &str, text: &str, ok: &str, close_after: std::time::Duration) {
    shown(key, title, text, ok, colour("done"), Some(close_after));
}

fn shown(key: &str, title: &str, text: &str, ok: &str, band: (u8, u8, u8), close_after: Option<std::time::Duration>) {
    close(key);
    let alert = Alert { title: wide(title), text: wide(text), ok: wide(ok), band, hover: false };
    let key = key.to_string();
    std::thread::spawn(move || run(key, alert, close_after));
}

/// Closes the overlay of `key`, when one is shown (what it asked for is done).
pub(crate) fn close(key: &str) {
    let windows: Vec<isize> = match SHOWN.lock() {
        Ok(mut shown) => {
            let (gone, kept): (Vec<_>, Vec<_>) = shown.drain(..).partition(|(known, _)| known == key);
            *shown = kept;
            gone.into_iter().map(|(_, window)| window).collect()
        }
        Err(_) => Vec::new(),
    };
    for window in windows {
        // SAFETY: posting to a window of this process; a window already gone makes the call fail, nothing else.
        unsafe { PostMessageW(window as HWND, WM_CLOSE, 0, 0) };
    }
}

fn run(key: String, alert: Alert, close_after: Option<std::time::Duration>) {
    let class: Vec<u16> = "QncAiAlert".encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: Win32 calls on this thread with buffers that live through each call; the window's
    // state is a box owned by the window and freed when it is destroyed.
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let mut window_class: WNDCLASSW = std::mem::zeroed();
        window_class.lpfnWndProc = Some(procedure);
        window_class.hInstance = instance;
        window_class.hCursor = LoadCursorW(std::ptr::null_mut(), IDC_ARROW);
        window_class.lpszClassName = class.as_ptr();
        RegisterClassW(&window_class);
        let (x, y) = ((GetSystemMetrics(SM_CXSCREEN) - size("notice_width")) / 2, (GetSystemMetrics(SM_CYSCREEN) - size("notice_height")) / 2);
        let window = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class.as_ptr(),
            class.as_ptr(),
            WS_POPUP,
            x,
            y,
            size("notice_width"),
            size("notice_height"),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        );
        if window.is_null() {
            return;
        }
        SetWindowLongPtrW(window, GWLP_USERDATA, Box::into_raw(Box::new(alert)) as isize);
        if let Ok(mut shown) = SHOWN.lock() {
            shown.push((key, window as isize));
        }
        ShowWindow(window, SW_SHOWNOACTIVATE);
        if let Some(after) = close_after {
            SetTimer(window, 1, after.as_millis().min(u128::from(u32::MAX)) as u32, None);
        }
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

unsafe fn state<'a>(window: HWND) -> Option<&'a mut Alert> {
    (GetWindowLongPtrW(window, GWLP_USERDATA) as *mut Alert).as_mut()
}

fn inside(rect: &RECT, lparam: LPARAM) -> bool {
    let (x, y) = ((lparam & 0xffff) as i16 as i32, ((lparam >> 16) & 0xffff) as i16 as i32);
    x >= rect.left && x < rect.right && y >= rect.top && y < rect.bottom
}

unsafe fn fill(dc: windows_sys::Win32::Graphics::Gdi::HDC, rect: &RECT, with: (u8, u8, u8)) {
    let brush = CreateSolidBrush(rgb(with.0, with.1, with.2));
    FillRect(dc, rect, brush);
    DeleteObject(brush);
}

unsafe fn text(dc: windows_sys::Win32::Graphics::Gdi::HDC, words: &[u16], mut rect: RECT, height: i32, bold: bool, format: u32) {
    let face: Vec<u16> = "Segoe UI".encode_utf16().chain(std::iter::once(0)).collect();
    let font = CreateFontW(-height, 0, 0, 0, if bold { FW_BOLD as i32 } else { FW_NORMAL as i32 }, 0, 0, 0, 0, 0, 0, 5, 0, face.as_ptr());
    let old = SelectObject(dc, font);
    DrawTextW(dc, words.as_ptr(), words.len() as i32, &mut rect, format);
    SelectObject(dc, old);
    DeleteObject(font);
}

unsafe extern "system" fn procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_PAINT => {
            let mut paint: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(window, &mut paint);
            if let Some(alert) = state(window) {
                let all = RECT { left: 0, top: 0, right: size("notice_width"), bottom: size("notice_height") };
                fill(dc, &all, colour("surface"));
                fill(dc, &RECT { left: 0, top: 0, right: size("notice_width"), bottom: size("notice_band") }, alert.band);
                let border = CreateSolidBrush(rgb(alert.band.0, alert.band.1, alert.band.2));
                FrameRect(dc, &all, border);
                DeleteObject(border);
                SetBkMode(dc, TRANSPARENT as i32);
                SetTextColor(dc, rgb(colour("text").0, colour("text").1, colour("text").2));
                text(dc, &alert.title, RECT { left: size("notice_margin"), top: size("notice_band") + 14, right: size("notice_width") - size("notice_margin"), bottom: size("notice_band") + 44 }, size("notice_title_size"), true, DT_SINGLELINE);
                text(dc, &alert.text, RECT { left: size("notice_margin"), top: size("notice_band") + 52, right: size("notice_width") - size("notice_margin"), bottom: size("notice_height") - size("notice_margin") - size("notice_button_height") - 8 }, size("notice_text_size"), false, DT_WORDBREAK);
                let ok = button();
                fill(dc, &ok, if alert.hover { colour("border") } else { colour("raised") });
                let rim = CreateSolidBrush(rgb(colour("border").0, colour("border").1, colour("border").2));
                FrameRect(dc, &ok, rim);
                DeleteObject(rim);
                text(dc, &alert.ok, ok, 16, true, DT_SINGLELINE | DT_CENTER | DT_VCENTER);
            }
            EndPaint(window, &paint);
            0
        }
        WM_MOUSEMOVE => {
            if let Some(alert) = state(window) {
                let hover = inside(&button(), lparam);
                if hover != alert.hover {
                    alert.hover = hover;
                    InvalidateRect(window, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_TIMER => {
            DestroyWindow(window);
            0
        }
        WM_LBUTTONUP => {
            if inside(&button(), lparam) {
                DestroyWindow(window);
            }
            0
        }
        WM_DESTROY => {
            if let Ok(mut shown) = SHOWN.lock() {
                shown.retain(|(_, known)| *known != window as isize);
            }
            let alert = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut Alert;
            if !alert.is_null() {
                SetWindowLongPtrW(window, GWLP_USERDATA, 0);
                drop(Box::from_raw(alert));
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(window, message, wparam, lparam),
    }
}
