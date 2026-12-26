//! The words of the QNC AI wizard: the same dictionaries as every other word (`languages/<code>`,
//! `qnc-ui-text`), for codes put together while the program runs. A code no dictionary has shows as
//! its code, never a made-up text.

use serde_json::Value;

/// The text of a code, when a dictionary has it.
pub fn said(code: &str) -> Option<String> {
    Some(qnc_ui_text::host().ok()?.get(code).ok()?.to_string())
}

/// The text of a code.
pub fn text(code: &str) -> String {
    said(code).unwrap_or_else(|| code.to_string())
}

/// The text of a code with `{name}` places filled.
pub fn fill(code: &str, values: &[(&str, &str)]) -> String {
    values.iter().fold(text(code), |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
}

/// A contract with every `@code` string replaced by its text.
pub fn resolve(value: &mut Value) {
    match value {
        Value::String(string) if string.starts_with('@') => *string = text(&string[1..]),
        Value::Array(items) => items.iter_mut().for_each(resolve),
        Value::Object(map) => map.values_mut().for_each(resolve),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_filled() {
        assert_eq!(fill("tray.continue", &[("step", "Import")]), "Go on: Import");
    }
}
