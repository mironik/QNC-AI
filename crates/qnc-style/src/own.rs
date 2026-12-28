//! The styles of the user (user 2026-12-26: "stil bi trebao pohranjivati i korisnicke razmjestaje
//! panela"; "opcija vracanja na originalne postavke ili ucitavanje nekog od spremljenih stilova").
//! The original (`style/qnc.style.json`) is locked: the program never writes it. What the user saves
//! is a file of its own in the user's folder (`data/users/<user>/styles/<id>.qncstyle`), only what
//! differs from the original and where the user put the panels, so it can be carried to another
//! computer. Which one is chosen, and the panels as they stand now, is `data/users/<user>/style.json`:
//! a panel moved is remembered by itself, a colour or a size when the user saves it.

use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
};

use serde_json::{json, Value};

use crate::{flat, holds, log, number, put, room, style, style_mut, Said, Style};

const FOLDER: &str = "styles";
const EXTENSION: &str = "qncstyle";
const CHOSEN: &str = "style.json";
/// The first letters of the id of a user's style.
const OWN: &str = "own-";

/// The places of the panels the user moved, by name (`e.left`).
pub(crate) type Panels = BTreeMap<String, f32>;

/// A style file of the user, read.
struct Own {
    name: String,
    changes: BTreeMap<String, Value>,
    panels: Panels,
}

fn panels_of(value: &Value) -> Panels {
    let numbers = value.as_object().into_iter().flatten().filter_map(|(name, value)| Some((name.clone(), value.as_f64()? as f32)));
    numbers.filter(|(_, at)| at.is_finite()).collect()
}

fn panels_said(panels: &Panels) -> Value {
    panels.iter().map(|(name, at)| (name.clone(), number(*at))).collect::<serde_json::Map<_, _>>().into()
}

fn file(root: &Path, id: &str) -> Result<PathBuf, String> {
    let plain = id.strip_prefix(OWN).is_some_and(|name| !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
    if !plain {
        return Err(format!("'{id}' is not a style of the user"));
    }
    Ok(qnc_user_settings::user_dir(root)?.join(FOLDER).join(format!("{id}.{EXTENSION}")))
}

fn read_own(root: &Path, id: &str) -> Result<Own, String> {
    let path = file(root, id)?;
    let said = |error: String| format!("{}: {error}", path.display());
    let text = std::fs::read_to_string(&path).map_err(|error| said(error.to_string()))?;
    let own: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|error| said(error.to_string()))?;
    let (Some(name), Some(changes)) = (own["name"].as_str(), own["changes"].as_object()) else { return Err(said("not a style".into())) };
    Ok(Own { name: name.into(), changes: changes.iter().map(|(name, value)| (name.clone(), value.clone())).collect(), panels: panels_of(&own["panels"]) })
}

fn may_write() -> Result<(), String> {
    if qnc_user_settings::guest() { Err("the guest only reads".into()) } else { Ok(()) }
}

/// Writes a file whole: beside it first, so a stop in the middle never leaves half.
fn write(path: &Path, text: &str) -> Result<(), String> {
    may_write()?;
    let said = |error: std::io::Error| format!("{}: {error}", path.display());
    let beside = path.with_extension("tmp");
    std::fs::create_dir_all(path.parent().unwrap_or(path)).map_err(said)?;
    std::fs::write(&beside, text).map_err(said)?;
    std::fs::rename(&beside, path).map_err(said)
}

/// The original with the changes laid over it; a change the original has no name for, or says in
/// another way, is left out and named.
pub(crate) fn over(original: &Value, changes: &BTreeMap<String, Value>) -> (Value, Vec<String>) {
    let (known, mut style, mut refused) = (flat(original), original.clone(), Vec::new());
    for (name, value) in changes {
        let fits = match (known.get(name), holds(value)) {
            (Some(Said::Size(built)), Some(Said::Size(new))) => room(name, *built).contains(&new),
            (Some(Said::Colour(built)), Some(Said::Colour(new))) => built.len() == new.len(),
            (Some(Said::Yes(_)), Some(Said::Yes(_))) => true,
            _ => false,
        };
        if !fits || !put(&mut style, name, value.clone()) {
            refused.push(name.clone());
        }
    }
    (style, refused)
}

fn take_in(style: &mut Style, own: Option<(String, Own)>) {
    let (now, panels) = match &own {
        Some((id, own)) => {
            let (now, refused) = over(&style.original, &own.changes);
            refused.iter().for_each(|name| log(&format!("{id}: {name} is not as the program needs it, the original stands")));
            (now, own.panels.clone())
        }
        None => (style.original.clone(), Panels::new()),
    };
    style.own = own.map(|(id, own)| (id, own.name));
    (style.said, style.saved, style.now) = (flat(&now), now.clone(), now);
    (style.panels, style.panels_moved) = (panels, false);
    style.version += 1;
}

/// The style the user chose, when the program starts.
pub(crate) fn begin(style: &mut Style, root: &Path) {
    let Ok(path) = qnc_user_settings::user_file(root, CHOSEN) else { return };
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    let chosen: Value = match serde_json::from_str(&text) {
        Ok(chosen) => chosen,
        Err(error) => return log(&format!("{}: {error}, the original stands", path.display())),
    };
    if let Some(id) = chosen["style"].as_str() {
        match read_own(root, id) {
            Ok(own) => take_in(style, Some((id.into(), own))),
            Err(error) => log(&format!("{error}, the original stands")),
        }
    }
    style.panels = panels_of(&chosen["panels"]);
}

/// The style of the user signed in now (another one signed in after the program started).
pub fn of_user(root: &Path) {
    let mut style = style_mut();
    take_in(&mut style, None);
    begin(&mut style, root);
    style.version += 1;
}

fn keep_chosen(style: &mut Style, root: &Path) -> Result<(), String> {
    let chosen = json!({ "style": style.own.as_ref().map(|(id, _)| id), "panels": panels_said(&style.panels) });
    write(&qnc_user_settings::user_file(root, CHOSEN)?, &format!("{chosen:#}\n"))?;
    style.panels_moved = false;
    Ok(())
}

/// The user's styles (id and name), by name, and what could not be read.
pub fn own_styles(root: &Path) -> (Vec<(String, String)>, Vec<String>) {
    let (mut read, mut errors) = (Vec::new(), Vec::new());
    let entries = qnc_user_settings::user_dir(root).ok().and_then(|dir| std::fs::read_dir(dir.join(FOLDER)).ok());
    for path in entries.into_iter().flatten().flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|extension| extension == EXTENSION)) {
        let id = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        match read_own(root, &id) {
            Ok(own) => read.push((id, own.name)),
            Err(error) => errors.push(error),
        }
    }
    read.sort_by_key(|(_, name)| name.to_lowercase());
    (read, errors)
}

/// The style of the user in use (id and name); `None`: the original.
pub fn chosen() -> Option<(String, String)> {
    style().own.clone()
}

/// Loads a style of the user, or the original (`None`): its colours, its sizes and its panels. What
/// was changed and not saved is let go.
pub fn choose(root: &Path, id: Option<&str>) -> Result<(), String> {
    let own = id.map(|id| read_own(root, id).map(|own| (id.to_string(), own))).transpose()?;
    let mut style = style_mut();
    take_in(&mut style, own);
    keep_chosen(&mut style, root)
}

/// Saves what is drawn now as a new style of the user called `name`, and uses it.
pub fn save_new(root: &Path, name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("a style needs a name".into());
    }
    let plain: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let plain = Some(plain.trim_matches('-')).filter(|plain| !plain.is_empty()).unwrap_or("style").to_string();
    let mut id = format!("{OWN}{plain}");
    for n in 2.. {
        if !file(root, &id)?.exists() {
            break;
        }
        id = format!("{OWN}{plain}-{n}");
    }
    let mut style = style_mut();
    write_own(&mut style, root, id, name.into())
}

/// Saves what is drawn now into the style of the user in use; the original is never written.
pub fn save(root: &Path) -> Result<(), String> {
    let mut style = style_mut();
    let Some((id, name)) = style.own.clone() else { return Err("the original style is locked".into()) };
    write_own(&mut style, root, id, name)
}

fn write_own(style: &mut Style, root: &Path, id: String, name: String) -> Result<(), String> {
    let changes = changed(&flat(&style.original), &style.said);
    let own = json!({ "name": name, "changes": changes, "panels": panels_said(&style.panels) });
    write(&file(root, &id)?, &crate::written(&own))?;
    (style.saved, style.own) = (style.now.clone(), Some((id, name)));
    keep_chosen(style, root)
}

fn changed(original: &HashMap<String, Said>, said: &HashMap<String, Said>) -> Value {
    let changed: BTreeMap<_, _> = said.iter().filter(|(name, said)| original.get(*name) != Some(said)).map(|(name, said)| (name.clone(), said.written())).collect();
    json!(changed)
}

/// Deletes a style of the user; when it is in use the original stands.
pub fn delete(root: &Path, id: &str) -> Result<(), String> {
    may_write()?;
    let path = file(root, id)?;
    std::fs::remove_file(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    if chosen().is_some_and(|(own, _)| own == id) {
        return choose(root, None);
    }
    Ok(())
}

/// Where the user put the panel `name` (`e.left`); `None`: where the layout has it.
pub fn panel(name: &str) -> Option<f32> {
    style().panels.get(name).copied()
}

/// The user moved the panel `name` there; kept by [`keep_panels`] once it is let go.
pub fn move_panel(name: &str, at: f32) {
    let mut style = style_mut();
    if at.is_finite() && style.panels.insert(name.into(), at) != Some(at) {
        style.panels_moved = true;
    }
}

/// Writes the panels the user moved, when they were; called when the mouse lets go.
pub fn keep_panels(root: &Path) {
    if !style().panels_moved {
        return;
    }
    let mut style = style_mut();
    if let Err(error) = keep_chosen(&mut style, root) {
        // Told once, not every frame.
        style.panels_moved = false;
        log(&format!("the panels were not kept: {error}"));
    }
}

/// Whether the user moved any panel from where the layout has it.
pub fn panels_placed() -> bool {
    !style().panels.is_empty()
}

/// Every panel back where the layout has it.
pub fn panels_back(root: &Path) -> Result<(), String> {
    let mut style = style_mut();
    style.panels.clear();
    keep_chosen(&mut style, root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_style_is_saved_loaded_and_the_original_comes_back_untouched() {
        let root = std::env::temp_dir().join(format!("qnc-style-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("data")).unwrap();
        choose(&root, None).unwrap();
        let original = crate::size("text.normal");
        assert!(save(&root).is_err(), "the original is locked");
        crate::set("text.normal", Said::Size(original + 3.0));
        move_panel("e.left", 0.42);
        save_new(&root, "Moj stil").unwrap();
        assert_eq!(chosen(), Some(("own-moj-stil".into(), "Moj stil".into())));
        let text = std::fs::read_to_string(file(&root, "own-moj-stil").unwrap()).unwrap();
        let said: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(said, json!({"name": "Moj stil", "changes": {"text.normal": number(original + 3.0)}, "panels": {"e.left": 0.42}}), "only what differs");

        choose(&root, None).unwrap();
        assert_eq!((crate::size("text.normal"), panel("e.left"), chosen()), (original, None, None));
        choose(&root, Some("own-moj-stil")).unwrap();
        assert_eq!((crate::size("text.normal"), panel("e.left")), (original + 3.0, Some(0.42)));

        // A panel moved is kept without a save, and is there when the program starts again.
        move_panel("e.left", 0.5);
        keep_panels(&root);
        let mut again = crate::original_style(None);
        begin(&mut again, &root);
        assert_eq!((again.panels.get("e.left").copied(), again.own.clone().map(|own| own.1)), (Some(0.5), Some("Moj stil".into())));
        assert_eq!(again.said.get("text.normal"), Some(&Said::Size(original + 3.0)));

        assert_eq!(own_styles(&root).0.len(), 1);
        delete(&root, "own-moj-stil").unwrap();
        assert_eq!((crate::size("text.normal"), own_styles(&root).0.len()), (original, 0));
        assert!(delete(&root, "../x").is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_change_the_original_has_no_place_for_is_left_out() {
        let original = json!({"a": {"high": 3, "ink": [1, 2, 3]}});
        let changes = [("a.high", json!(9)), ("a.ink", json!([1, 2])), ("b.none", json!(1))].map(|(name, value)| (name.to_string(), value)).into();
        assert_eq!(over(&original, &changes), (json!({"a": {"high": 9, "ink": [1, 2, 3]}}), vec!["a.ink".into(), "b.none".into()]));
    }
}
