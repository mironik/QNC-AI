//! Every key of the keyboard by its catalog name, and what it says on the keyboard in use.

use eframe::egui::Key;

/// The catalog `key` of an egui key.
pub(super) fn key_name(key: &Key) -> Option<String> {
    let name = match key {
        Key::ArrowLeft => "ArrowLeft",
        Key::ArrowRight => "ArrowRight",
        Key::ArrowUp => "ArrowUp",
        Key::ArrowDown => "ArrowDown",
        Key::Space => " ",
        Key::OpenBracket => "[",
        Key::CloseBracket => "]",
        Key::Quote => "'",
        // A press of these is only their place on the keyboard (`code`).
        Key::Colon | Key::Pipe | Key::Questionmark | Key::Exclamationmark | Key::OpenCurlyBracket | Key::CloseCurlyBracket => return None,
        other => other.name(),
    };
    Some(name.to_string())
}

/// The catalog `code` of an egui key (the names of a browser's `KeyboardEvent.code`).
pub(super) fn key_code(key: &Key) -> Option<String> {
    let code = match key {
        Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown => return key_name(key),
        Key::OpenBracket => "BracketLeft",
        Key::CloseBracket => "BracketRight",
        Key::Quote => "Quote",
        Key::Backtick => "Backquote",
        Key::Equals => "Equal",
        Key::Plus => "NumpadAdd",
        Key::Colon | Key::Pipe | Key::Questionmark | Key::Exclamationmark | Key::OpenCurlyBracket | Key::CloseCurlyBracket | Key::Copy | Key::Cut | Key::Paste => return None,
        other => {
            let name = other.name();
            return Some(match name.as_bytes() {
                [letter] if letter.is_ascii_alphabetic() => format!("Key{name}"),
                [digit] if digit.is_ascii_digit() => format!("Digit{name}"),
                _ => name.to_string(),
            });
        }
    };
    Some(code.to_string())
}

/// The code of a press. A letter is the one printed on the key, not its place: on a Croatian
/// keyboard (QWERTZ) Y and Z stand where the American one has Z and Y, and Ctrl+Z is the key Z.
pub(super) fn code_of(key: &Key, physical: Option<&Key>) -> Option<String> {
    let letter = key.name().len() == 1 && key.name().as_bytes()[0].is_ascii_alphabetic();
    if letter { key_code(key) } else { physical.and_then(key_code).or_else(|| key_code(key)) }
}

/// What the key of `code` says: a sign as printed on the keyboard in use (`BracketLeft` is Š on a
/// Croatian one), else its name.
pub(super) fn label(code: &str) -> String {
    let (scan, sign) = match code {
        "BracketLeft" | "OpenBracket" => (0x1A, "["),
        "BracketRight" | "CloseBracket" => (0x1B, "]"),
        "Semicolon" => (0x27, ";"),
        "Quote" => (0x28, "'"),
        "Backquote" => (0x29, "`"),
        "Backslash" => (0x2B, "\\"),
        "Comma" => (0x33, ","),
        "Period" => (0x34, "."),
        "Slash" => (0x35, "/"),
        "Minus" => (0x0C, "-"),
        "Equal" => (0x0D, "="),
        "NumpadAdd" => return "Num +".into(),
        _ => return code.strip_prefix("Key").filter(|letter| letter.len() == 1).unwrap_or(code).to_string(),
    };
    printed(scan).unwrap_or_else(|| sign.to_string())
}

/// The sign the operating system puts on the key of this scan code.
#[cfg(windows)]
fn printed(scan: u32) -> Option<String> {
    #[link(name = "user32")]
    extern "system" {
        fn MapVirtualKeyW(code: u32, map: u32) -> u32;
    }
    const SCAN_TO_KEY: u32 = 1;
    const KEY_TO_CHAR: u32 = 2;
    // SAFETY: both calls take plain numbers and give one.
    let sign = unsafe { MapVirtualKeyW(MapVirtualKeyW(scan, SCAN_TO_KEY), KEY_TO_CHAR) } & 0xFFFF;
    char::from_u32(sign).filter(|sign| !sign.is_control()).map(|sign| sign.to_uppercase().to_string())
}

#[cfg(not(windows))]
fn printed(_: u32) -> Option<String> {
    None
}
