//! Where the navigation of the desktop stands (user 2026-12-26: "za taj desktop moras omoguciti
//! gornje, donje ili bocne navigacije; to ce korisnik postaviti u postavkama"). The setting of the
//! user signed in (`data/users/<user>/desk-navigation.json`); without a choice the one of the
//! contract (`contracts/desk-navigation.json`). No drawing.

use std::path::Path;

use serde::{Deserialize, Serialize};

pub const MODULE_ID: &str = "qnc.module.desk-place";

const CONTRACT: &str = include_str!("../../../contracts/desk-navigation.json");
const FILE: &str = "desk-navigation.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Top,
    Bottom,
    Left,
    Right,
}

impl Place {
    /// Its name in the setting and in the dictionary (`user.navigation_<code>`).
    pub fn code(self) -> &'static str {
        match self {
            Place::Top => "top",
            Place::Bottom => "bottom",
            Place::Left => "left",
            Place::Right => "right",
        }
    }
}

#[derive(Deserialize)]
struct Contract {
    places: Vec<Place>,
    place: Place,
}

#[derive(Serialize, Deserialize)]
struct Setting {
    place: Place,
}

fn contract() -> Result<Contract, String> {
    serde_json::from_str(CONTRACT).map_err(|error| format!("contracts/desk-navigation.json: {error}"))
}

/// The places the user can choose.
pub fn places() -> Result<Vec<Place>, String> {
    Ok(contract()?.places)
}

/// Where the user wants the navigation. A setting that cannot be read is an error.
pub fn chosen(root: &Path) -> Result<Place, String> {
    let Some(path) = qnc_user_settings::read_from(root, FILE) else { return Ok(contract()?.place) };
    let text = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    serde_json::from_str::<Setting>(&text).map(|setting| setting.place).map_err(|error| format!("{}: {error}", path.display()))
}

/// Keeps the user's choice, one of [`places`] by its code.
pub fn choose(root: &Path, code: &str) -> Result<(), String> {
    let place = places()?.into_iter().find(|place| place.code() == code).ok_or_else(|| format!("no place of the navigation '{code}'"))?;
    qnc_user_settings::write(root, FILE, &serde_json::to_string(&Setting { place }).map_err(|error| error.to_string())?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_navigation_stands_on_top_until_the_user_chooses_and_stays_where_chosen() {
        let root = std::env::temp_dir().join(format!("qnc-desk-place-{}", std::process::id()));
        std::fs::create_dir_all(root.join("data")).unwrap();
        assert_eq!(chosen(&root), Ok(Place::Top));
        for place in places().unwrap() {
            choose(&root, place.code()).unwrap();
            assert_eq!(chosen(&root), Ok(place));
        }
        assert!(choose(&root, "middle").is_err());
        assert_eq!(chosen(&root), Ok(Place::Right), "a wrong choice writes nothing");
        std::fs::write(qnc_user_settings::user_file(&root, FILE).unwrap(), "{").unwrap();
        assert!(chosen(&root).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
