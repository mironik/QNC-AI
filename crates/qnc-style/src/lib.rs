//! The style of QNC-AI, apart from the code that runs (user 2026-12-26: "jedno je sortkat, to je
//! funkcija; boja i velicine prozora i elemenata nisu funkcije, to je stil"; "jedno se odnosi na
//! izvrsni kod, drugo na UI"). One file, `style/qnc.style.json`, holds every colour and size under a
//! name (`zoom.lane_height`, `colors.window.border`); the code that draws asks for the name and
//! knows no number. Nothing here says what a window does.
//!
//! The file is read when a program starts, so a style is made without building a program. A file
//! that cannot be used, or a name it lacks, is told in the log and the style the program was built
//! with stands for it: a mistake in a style never leaves the user without a window.

use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
    sync::{LazyLock, RwLock},
};

use serde_json::{Map, Value};

mod own;

pub use own::{choose, chosen, delete, keep_panels, of_user, move_panel, own_styles, panel, panels_back, panels_placed, save, save_new};

/// The style file, under the QNC root.
pub const FILE: &str = "style/qnc.style.json";

/// The style the program was built with.
const BUILT_IN: &str = include_str!("../../../style/qnc.style.json");

/// One thing the style says.
#[derive(Debug, Clone, PartialEq)]
pub enum Said {
    Size(f32),
    /// Red, green, blue and, when it has one, its opacity.
    Colour(Vec<u8>),
    Yes(bool),
}

struct Style {
    /// The locked style everybody has, and the one drawn now, as last saved.
    original: Value,
    now: Value,
    saved: Value,
    said: HashMap<String, Said>,
    /// The user's style in use (id and name), and the panels as the user put them.
    own: Option<(String, String)>,
    panels: own::Panels,
    panels_moved: bool,
    version: u64,
}

static STYLE: LazyLock<RwLock<Style>> = LazyLock::new(|| {
    let root = qnc_dev_diagnostics::resolve_qnc_root();
    let mut style = original_style(root.as_deref());
    if let Some(root) = root {
        own::begin(&mut style, &root);
    }
    RwLock::new(style)
});

/// The original style of `root`; without a root there is no file to read and the built one stands.
fn original_style(root: Option<&Path>) -> Style {
    let built: Value = serde_json::from_str(BUILT_IN).unwrap_or_else(|error| panic!("{FILE}: {error}"));
    let mut now = built.clone();
    if let Some(root) = root {
        match std::fs::read_to_string(root.join(FILE)).map_err(|error| error.to_string()).and_then(|text| read(&built, &text)) {
            Ok((style, refused)) => {
                now = style;
                refused.iter().for_each(|name| log(&format!("{name} is not as the program needs it, the built one stands")));
            }
            Err(error) => log(&format!("not used, the built one stands: {error}")),
        }
    }
    Style { original: now.clone(), said: flat(&now), saved: now.clone(), now, own: None, panels: Default::default(), panels_moved: false, version: 1 }
}

fn log(line: &str) {
    qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("style {FILE}: {line}"));
}

/// The style of `text` over the built one, and the names it says in another way than the program
/// needs. A name the file lacks is the built one's.
fn read(built: &Value, text: &str) -> Result<(Value, Vec<String>), String> {
    // A text editor may write the mark of UTF-8 first.
    let file: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|error| error.to_string())?;
    if !file.is_object() {
        return Err("not a style".into());
    }
    let (mut style, mut refused) = (built.clone(), Vec::new());
    take(&mut style, &file, "", &mut refused);
    Ok((style, refused))
}

fn take(style: &mut Value, file: &Value, name: &str, refused: &mut Vec<String>) {
    if let Some(built) = holds(style) {
        let fits = match (built, holds(file)) {
            (Said::Size(built), Some(Said::Size(new))) => room(name, built).contains(&new),
            (Said::Colour(built), Some(Said::Colour(new))) => built.len() == new.len(),
            (Said::Yes(_), Some(Said::Yes(_))) => true,
            _ => false,
        };
        if fits {
            *style = file.clone();
        } else {
            refused.push(name.into());
        }
        return;
    }
    match (style, file) {
        (Value::Object(style), Value::Object(file)) => {
            for (key, value) in style.iter_mut() {
                if let Some(said) = file.get(key) {
                    take(value, said, &joined(name, key), refused);
                }
            }
        }
        (Value::Array(style), Value::Array(file)) if style.len() == file.len() => {
            for (at, (value, said)) in style.iter_mut().zip(file).enumerate() {
                take(value, said, &joined(name, &at.to_string()), refused);
            }
        }
        (style @ Value::String(_), Value::String(_)) => *style = file.clone(),
        _ => refused.push(name.into()),
    }
}

fn joined(name: &str, key: &str) -> String {
    if name.is_empty() { key.into() } else { format!("{name}.{key}") }
}

/// How small and how large the size `name` may be, from the one the program was built with: a letter or
/// a window too small to see is no style.
pub fn room(name: &str, built: f32) -> std::ops::RangeInclusive<f32> {
    let last = name.rsplit('.').next().unwrap_or(name);
    if built <= 0.0 {
        // More or less than another size.
        return if last.ends_with("_size") { -20.0..=30.0 } else { 0.0..=800.0 };
    }
    if built < 1.0 {
        return 0.05..=0.95;
    }
    if last.starts_with("window_") || last.starts_with("browser_width") || last.starts_with("browser_height") {
        return 300.0..=2400.0;
    }
    let least = if name.starts_with("text.") || last.contains("font") || last.ends_with("_size") { 6.0 } else { 0.0 };
    least..=(built * 6.0).max(60.0)
}

/// The size `name` as the program was built.
pub fn built_size(name: &str) -> Option<f32> {
    static BUILT: LazyLock<HashMap<String, Said>> = LazyLock::new(|| serde_json::from_str(BUILT_IN).map(|built: Value| flat(&built)).unwrap_or_default());
    match BUILT.get(name) {
        Some(Said::Size(size)) => Some(*size),
        _ => None,
    }
}

/// What one value says: a size, a colour (three or four numbers) or yes and no.
fn holds(value: &Value) -> Option<Said> {
    match value {
        Value::Number(number) => number.as_f64().map(|number| Said::Size(number as f32)),
        Value::Bool(yes) => Some(Said::Yes(*yes)),
        Value::Array(parts) if (3..=4).contains(&parts.len()) => {
            parts.iter().map(|part| part.as_u64().and_then(|part| u8::try_from(part).ok())).collect::<Option<Vec<u8>>>().map(Said::Colour)
        }
        _ => None,
    }
}

fn flat(style: &Value) -> HashMap<String, Said> {
    fn walk(value: &Value, name: &str, said: &mut HashMap<String, Said>) {
        if let Some(one) = holds(value) {
            said.insert(name.into(), one);
            return;
        }
        match value {
            Value::Object(inner) => inner.iter().for_each(|(key, value)| walk(value, &joined(name, key), said)),
            Value::Array(inner) => inner.iter().enumerate().for_each(|(at, value)| walk(value, &joined(name, &at.to_string()), said)),
            _ => {}
        }
    }
    let mut said = HashMap::new();
    walk(style, "", &mut said);
    said
}

fn style() -> std::sync::RwLockReadGuard<'static, Style> {
    STYLE.read().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn style_mut() -> std::sync::RwLockWriteGuard<'static, Style> {
    STYLE.write().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The size called `name`. A name the style does not have is an error of the program, never a guess.
pub fn size(name: &str) -> f32 {
    match style().said.get(name) {
        Some(Said::Size(size)) => *size,
        _ => panic!("{FILE} has no size '{name}'"),
    }
}

/// The colour called `name`: red, green and blue.
pub fn colour(name: &str) -> [u8; 3] {
    match style().said.get(name) {
        Some(Said::Colour(parts)) => [parts[0], parts[1], parts[2]],
        _ => panic!("{FILE} has no colour '{name}'"),
    }
}

pub fn has(name: &str) -> bool {
    style().said.contains_key(name)
}

/// Everything the style says, by name.
pub fn all() -> BTreeMap<String, Said> {
    style().said.iter().map(|(name, said)| (name.clone(), said.clone())).collect()
}

/// The part of the style called `name` (a group), as it is.
pub fn part(name: &str) -> Value {
    name.split('.').try_fold(&style().now, |value, key| value.get(key)).cloned().unwrap_or(Value::Null)
}

/// Puts the style's group `name` into the layout of a form: what the layout says a thing does stays
/// in the layout, how large and in which colour it is comes from here.
pub fn dress(layout: &mut Value, name: &str) {
    lay(layout, &part(name));
}

fn lay(layout: &mut Value, style: &Value) {
    match (&mut *layout, style) {
        (Value::Object(layout), Value::Object(style)) => style.iter().for_each(|(key, value)| lay(layout.entry(key.clone()).or_insert(Value::Null), value)),
        (Value::Array(layout), Value::Array(style)) if style.iter().all(Value::is_object) => layout.iter_mut().zip(style).for_each(|(layout, value)| lay(layout, value)),
        _ => *layout = style.clone(),
    }
}

/// Goes up with every change, so a form knows when to draw itself anew.
pub fn version() -> u64 {
    style().version
}

/// Changes one name for this program, not yet saved; a name the style does not have in this
/// way is left alone.
pub fn set(name: &str, said: Said) {
    let mut style = style_mut();
    let fits = matches!((style.said.get(name), &said), (Some(Said::Size(_)), Said::Size(_)) | (Some(Said::Yes(_)), Said::Yes(_)))
        || matches!((style.said.get(name), &said), (Some(Said::Colour(own)), Said::Colour(new)) if own.len() == new.len());
    if !fits || style.said.get(name) == Some(&said) {
        return;
    }
    let written = said.written();
    if !put(&mut style.now, name, written) {
        return;
    }
    style.said.insert(name.into(), said);
    style.version += 1;
}

/// Puts `new` where the style has `name`; false when it has none.
fn put(style: &mut Value, name: &str, new: Value) -> bool {
    let slot = name.split('.').try_fold(style, |value, key| match value {
        Value::Array(inner) => key.parse::<usize>().ok().and_then(|at| inner.get_mut(at)),
        value => value.get_mut(key),
    });
    slot.map(|slot| *slot = new).is_some()
}

impl Said {
    /// As a person writes it: 0.365, not 0.36500000953674316.
    fn written(&self) -> Value {
        match self {
            Said::Size(size) => number(*size),
            Said::Colour(parts) => serde_json::json!(parts),
            Said::Yes(yes) => Value::Bool(*yes),
        }
    }
}

fn number(size: f32) -> Value {
    let size = (f64::from(size) * 10_000.0).round() / 10_000.0;
    if size.fract() == 0.0 { serde_json::json!(size as i64) } else { serde_json::json!(size) }
}

/// Whether `name` differs from what is saved.
pub fn moved(name: &str) -> bool {
    let style = style();
    flat(&style.saved).get(name) != style.said.get(name)
}

/// The names that differ from what is saved.
pub fn changes() -> Vec<String> {
    let style = style();
    if style.now == style.saved {
        return Vec::new();
    }
    let saved = flat(&style.saved);
    style.said.iter().filter(|(name, said)| saved.get(*name) != Some(said)).map(|(name, _)| name.clone()).collect()
}

/// Back to what is saved: one name, or everything.
pub fn back(name: Option<&str>) {
    let mut guard = style_mut();
    match name {
        Some(name) => {
            let said = flat(&guard.saved).remove(name);
            drop(guard);
            if let Some(said) = said {
                set(name, said);
            }
        }
        None => {
            guard.now = guard.saved.clone();
            guard.said = flat(&guard.saved);
            guard.version += 1;
        }
    }
}

/// The style as a person reads it: a name in a line, a colour in one line.
pub fn written(style: &Value) -> String {
    fn put(value: &Value, tab: usize, text: &mut String) {
        let line = |tab: usize| format!("\n{}", "  ".repeat(tab));
        match value {
            Value::Object(inner) if !inner.is_empty() => {
                text.push('{');
                for (at, (key, value)) in inner.iter().enumerate() {
                    text.push_str(&format!("{}{}{}: ", if at > 0 { "," } else { "" }, line(tab + 1), Value::String(key.clone())));
                    put(value, tab + 1, text);
                }
                text.push_str(&format!("{}}}", line(tab)));
            }
            Value::Array(inner) => {
                let parts: Vec<String> = inner.iter().map(|value| value.to_string().replace(',', ", ").replace(':', ": ")).collect();
                text.push_str(&format!("[{}]", parts.join(", ")));
            }
            value => text.push_str(&value.to_string()),
        }
    }
    let mut text = String::new();
    // The name first, then the groups.
    let mut style = style.clone();
    let name = style.as_object_mut().and_then(|style: &mut Map<String, Value>| style.remove("name"));
    put(&style, 0, &mut text);
    if let Some(name) = name {
        text = text.replacen("{\n", &format!("{{\n  \"name\": {name},\n"), 1);
    }
    text + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_style_stands_over_the_built_one_and_what_it_says_wrong_is_refused() {
        let built = json!({"name": "QNC", "a": {"high": 3.0, "ink": [1, 2, 3], "on": true, "list": [{"rgb": [1, 1, 1]}]}});
        let (style, refused) = read(&built, "\u{feff}{\"name\":\"Mine\",\"a\":{\"high\":\"tall\",\"ink\":[9,9,9],\"unknown\":1,\"list\":[{\"rgb\":[5,5,5]}]}}").unwrap();
        assert_eq!(style, json!({"name": "Mine", "a": {"high": 3.0, "ink": [9, 9, 9], "on": true, "list": [{"rgb": [5, 5, 5]}]}}));
        assert_eq!(refused, ["a.high"]);
        assert!(read(&built, "broken").is_err());
    }

    #[test]
    fn the_style_is_laid_into_a_layout_and_leaves_its_functions() {
        let mut layout = json!({"row": {"label": "Row", "action": "go"}, "kinds": [{"seconds": 2}, {"seconds": 3}]});
        lay(&mut layout, &json!({"row": {"height": 24.0}, "kinds": [{"rgb": [1, 2, 3]}, {"rgb": [4, 5, 6]}]}));
        assert_eq!(layout, json!({"row": {"label": "Row", "action": "go", "height": 24.0}, "kinds": [{"seconds": 2, "rgb": [1, 2, 3]}, {"seconds": 3, "rgb": [4, 5, 6]}]}));
    }

    /// User 2026-12-28: "ne smijes imati nista manje od sistemskog fonta". The menu of the tray is in points of Windows.
    #[test]
    fn no_letters_are_smaller_than_the_text() {
        let said = flat(&serde_json::from_str(BUILT_IN).unwrap());
        let text = built_size("controls.font_ui").unwrap();
        for (name, one) in said.iter().filter(|(name, _)| *name != "tray.menu_font_size") {
            let last = name.rsplit('.').next().unwrap();
            let letters = name.starts_with("text.") || last.contains("font") || ["label_size", "text_size", "header_label_size", "header_value_size"].contains(&last);
            if let (true, Said::Size(size)) = (letters, one) {
                assert!(*size >= text, "{name} {size}");
            }
        }
    }

    #[test]
    fn the_built_style_is_written_as_it_reads() {
        let built: Value = serde_json::from_str(BUILT_IN).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&written(&built)).unwrap(), built);
        assert_eq!(written(&built), BUILT_IN.replace("\r\n", "\n"), "Save keeps the form of the file");
    }
}
