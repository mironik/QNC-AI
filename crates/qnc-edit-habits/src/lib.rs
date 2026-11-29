//! The editing habits of the user (user 2026-11-29: "ovo je softver za brzu montažu vijesti, tu
//! postavke mogu ekstremno pomoći... razni korisnici imaju različite načine razmišljanja, netko
//! radi više mišem, netko tipkovnicom"). Where the application may behave in more than one way
//! for the same gesture, the way is a habit the user chooses in Settings, not code: the habits
//! are listed by a contract (`contracts/edit-habits.json`: id, choices, default), kept in the
//! user's folder (`data/users/<user>/edit-habits.json`, `qnc-user-settings`) and asked for by
//! id. A block asks [`is`] or [`choice`]; it never reads the file. A new habit is a line of the
//! contract, its texts and the block that asks for it. The default of a habit is what the
//! application did before the habit could be chosen, so nothing changes until the user chooses.
//! What a running program asks is read once a run (a changed habit works after the form is
//! opened again).

use std::{collections::BTreeMap, path::Path};

pub const MODULE_ID: &str = "qnc.module.edit-habits";

/// The habits of the user signed in (`data/users/<user>/edit-habits.json`), else of this computer.
pub const SETTING_FILE: &str = "edit-habits.json";

/// A left click while IN or OUT of the source timeline is taken keeps the mark as Enter does
/// (`on`), or only moves the playhead and the mark waits for Enter (`off`).
pub const CLICK_KEEPS: &str = "click_keeps";

const CONTRACT: &str = include_str!("../../../contracts/edit-habits.json");

/// A habit the contract lists: its id, what may be chosen and what holds when nothing is.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Habit {
    pub id: String,
    pub choices: Vec<String>,
    pub default: String,
}

#[derive(serde::Deserialize)]
struct Contract {
    habits: Vec<Habit>,
}

/// The habits of the contract, in its order. A contract that cannot be read gives none (the
/// test of this block reads it).
pub fn habits() -> &'static [Habit] {
    static HABITS: std::sync::OnceLock<Vec<Habit>> = std::sync::OnceLock::new();
    HABITS.get_or_init(|| habits_of(CONTRACT).unwrap_or_default())
}

fn habits_of(json: &str) -> Result<Vec<Habit>, String> {
    let contract: Contract = serde_json::from_str(json).map_err(|error| error.to_string())?;
    for habit in &contract.habits {
        if habit.id.is_empty() || habit.choices.len() < 2 || !habit.choices.contains(&habit.default) {
            return Err(format!("habit '{}': at least two choices, its default among them", habit.id));
        }
    }
    Ok(contract.habits)
}

/// What the user of `root` chose for each habit (the default where nothing, or something the
/// contract does not list, is chosen).
pub fn chosen(root: &Path) -> BTreeMap<String, String> {
    let kept: BTreeMap<String, String> = qnc_user_settings::read_from(root, SETTING_FILE)
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    habits()
        .iter()
        .map(|habit| {
            let value = kept.get(&habit.id).filter(|value| habit.choices.contains(value)).unwrap_or(&habit.default);
            (habit.id.clone(), value.clone())
        })
        .collect()
}

/// Keeps `value` as the user's choice of the habit `id`; the other habits stay as they are.
pub fn choose(root: &Path, id: &str, value: &str) -> Result<(), String> {
    let habit = habits().iter().find(|habit| habit.id == id).ok_or_else(|| format!("no habit '{id}'"))?;
    if !habit.choices.iter().any(|choice| choice == value) {
        return Err(format!("habit '{id}' has no choice '{value}'"));
    }
    let mut all = chosen(root);
    all.insert(id.to_string(), value.to_string());
    let text = serde_json::to_string_pretty(&all).map_err(|error| error.to_string())?;
    qnc_user_settings::write(root, SETTING_FILE, &text)
}

/// What the user of this program's QNC root chose for the habit `id` (its default when the root
/// is not found; an empty text for a habit the contract does not list). Read once a run.
pub fn choice(id: &str) -> String {
    static CHOSEN: std::sync::OnceLock<BTreeMap<String, String>> = std::sync::OnceLock::new();
    let all = CHOSEN.get_or_init(|| match qnc_dev_diagnostics::locate_qnc_root() {
        Some(root) => chosen(&root),
        None => habits().iter().map(|habit| (habit.id.clone(), habit.default.clone())).collect(),
    });
    all.get(id).cloned().unwrap_or_default()
}

/// Whether the user chose `on` for the habit `id`.
pub fn is(id: &str) -> bool {
    choice(id) == "on"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_contract_lists_habits_each_with_its_default_among_its_choices() {
        let habits = habits_of(CONTRACT).unwrap();
        assert!(habits.iter().any(|habit| habit.id == CLICK_KEEPS && habit.default == "off"), "what the application did before stays the default");
        assert!(habits_of(r#"{"habits":[{"id":"x","choices":["a","b"],"default":"c"}]}"#).is_err());
        assert!(habits_of(r#"{"habits":[{"id":"x","choices":["a"],"default":"a"}]}"#).is_err());
    }

    #[test]
    fn a_habit_holds_its_default_until_the_user_chooses_and_only_a_listed_choice_is_kept() {
        let root = std::env::temp_dir().join(format!("qnc-edit-habits-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("data")).unwrap();
        assert_eq!(chosen(&root).get(CLICK_KEEPS).map(String::as_str), Some("off"));
        if qnc_user_settings::user_name().is_ok() {
            choose(&root, CLICK_KEEPS, "on").unwrap();
            assert_eq!(chosen(&root).get(CLICK_KEEPS).map(String::as_str), Some("on"));
        }
        assert!(choose(&root, CLICK_KEEPS, "sometimes").is_err());
        assert!(choose(&root, "no_such_habit", "on").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
