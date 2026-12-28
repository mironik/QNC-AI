//! The user's own layouts (user 2026-12-26: "moras omoguciti gradnju korisnickih sortkata"): each a
//! file of its own in the user's folder (`data/users/<user>/keyboard/<id>.qnckeys`, JSON), so it can
//! be carried to another computer. The catalog's layouts are locked: they are never written. This block
//! keeps the files; what is in one is `qnc_keyboard_shortcut::KeyLayout`'s to say.

use std::path::{Path, PathBuf};

/// The first letters of the id of a user's own layout; no preset of the catalog has them.
pub const OWN: &str = "own-";
const FOLDER: &str = "keyboard";
const EXTENSION: &str = "qnckeys";

fn folder(root: &Path) -> Result<PathBuf, String> {
    Ok(qnc_user_settings::user_dir(root)?.join(FOLDER))
}

fn file(root: &Path, id: &str) -> Result<PathBuf, String> {
    let plain = id.strip_prefix(OWN).is_some_and(|name| !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
    if !plain {
        return Err(format!("'{id}' is not a layout of the user"));
    }
    Ok(folder(root)?.join(format!("{id}.{EXTENSION}")))
}

/// The user's layouts (id and file), by id, and what could not be read.
pub fn layouts(root: &Path) -> (Vec<(String, String)>, Vec<String>) {
    let (mut read, mut errors) = (Vec::new(), Vec::new());
    let entries = folder(root).ok().and_then(|folder| std::fs::read_dir(folder).ok());
    for path in entries.into_iter().flatten().flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|extension| extension == EXTENSION)) {
        let id = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        match read_layout(root, &id) {
            Ok(text) => read.push((id, text)),
            Err(error) => errors.push(error),
        }
    }
    read.sort();
    (read, errors)
}

pub fn read_layout(root: &Path, id: &str) -> Result<String, String> {
    let path = file(root, id)?;
    std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))
}

/// The id of a new layout called `name`: one no file has.
pub fn new_id(root: &Path, name: &str) -> Result<String, String> {
    let plain: String = name.trim().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let plain = plain.trim_matches('-');
    let plain = if plain.is_empty() { "keys" } else { plain };
    let folder = folder(root)?;
    let mut id = format!("{OWN}{plain}");
    for n in 2.. {
        if !folder.join(format!("{id}.{EXTENSION}")).exists() {
            break;
        }
        id = format!("{OWN}{plain}-{n}");
    }
    Ok(id)
}

/// Writes the layout whole: beside its file first, so a stop in the middle never leaves half of it.
pub fn save_layout(root: &Path, id: &str, text: &str) -> Result<(), String> {
    if qnc_user_settings::guest() {
        return Err("the guest only reads".into());
    }
    let path = file(root, id)?;
    let said = |error: std::io::Error| format!("{}: {error}", path.display());
    std::fs::create_dir_all(folder(root)?).map_err(said)?;
    let beside = path.with_extension("tmp");
    std::fs::write(&beside, text).map_err(said)?;
    std::fs::rename(&beside, &path).map_err(said)
}

pub fn delete_layout(root: &Path, id: &str) -> Result<(), String> {
    if qnc_user_settings::guest() {
        return Err("the guest only reads".into());
    }
    let path = file(root, id)?;
    std::fs::remove_file(&path).map_err(|error| format!("{}: {error}", path.display()))
}

/// The same error is told once, not every second it stands.
pub(super) fn tell_once(error: &str) {
    static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    let Ok(mut last) = LAST.lock() else { return };
    if *last != error {
        *last = error.to_string();
        qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("keyboard layout: {error}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layout_is_a_file_of_the_user_and_only_theirs_is_written() {
        let root = std::env::temp_dir().join(format!("qnc-key-layouts-{}", std::process::id()));
        std::fs::create_dir_all(root.join("data")).unwrap();
        let first = new_id(&root, "Moj Premiere").unwrap();
        save_layout(&root, &first, "{}").unwrap();
        let second = new_id(&root, "Moj Premiere").unwrap();
        assert_ne!(first, second, "the same name never overwrites");
        save_layout(&root, &second, "{}").unwrap();
        assert_eq!(layouts(&root).0.len(), 2);
        crate::choose_preset(&root, &first).unwrap();
        assert_eq!(crate::read_chosen(&root), Some(crate::Chosen::Layout { id: first.clone(), text: "{}".into() }));
        delete_layout(&root, &first).unwrap();
        assert_eq!(crate::read_chosen(&root), None, "a layout that is gone leaves the catalog's own keys");
        assert!(save_layout(&root, "default", "{}").is_err(), "a locked layout is not written");
        assert!(read_layout(&root, "own-../../x").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
