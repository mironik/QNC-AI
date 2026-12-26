//! Keyboard layouts (user 2026-12-26: "qnc ce imati svoj zakljucan raspored, na osnovu njega moze
//! napraviti svoj modificirani; za postavke ostalih programa mi bi trebali imati definirane veze na
//! nase sifre"). A layout is only what it binds otherwise than the layout it stands on: the other
//! editing programs of the catalog and the user's own stand on another, the QNC layout on none.
//! What a layout does not name keeps the key of the one below it, so a function added to QNC later
//! has its key in every layout; a key a layout gives to a function is taken from the others.

use std::collections::{BTreeMap, HashMap};

use serde_json::{json, Value};

use super::{parse_chord, KeyChord, ShortcutCatalog, ShortcutPreset};

/// The scopes whose keys a layout may change: those of the editing forms and the desktop.
pub const EDIT_SCOPES: [&str; 6] = ["storyboard", "source_timeline", "ingest", "desktop", "off", "timeline_modal"];
/// Actions with a key in a window of fixed keys that must be the same as in the forms (the key that
/// opens the project history closes it).
const EVERYWHERE: [&str; 1] = ["project_history_open"];

type Scopes = HashMap<String, HashMap<String, Vec<KeyChord>>>;

/// A layout: its name, the layout it stands on and the functions it binds itself (no chord: none).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyLayout {
    pub id: String,
    pub name: String,
    pub base: String,
    pub keys: BTreeMap<String, Vec<KeyChord>>,
}

impl KeyLayout {
    /// The layout `id` of a layout file (`name`, `base`, `keys`).
    pub fn from_json(id: &str, contents: &str) -> Result<Self, String> {
        let value: Value = serde_json::from_str(contents).map_err(|error| format!("{id}: {error}"))?;
        Self::from_value(id, &value)
    }

    pub(super) fn from_value(id: &str, value: &Value) -> Result<Self, String> {
        let text = |field: &str| value.get(field).and_then(Value::as_str).filter(|text| !text.trim().is_empty());
        let base = text("base").ok_or_else(|| format!("{id}: the layout names no 'base'"))?;
        let bound = value.get("keys").and_then(Value::as_object).ok_or_else(|| format!("{id}: the layout has no 'keys'"))?;
        let mut keys = BTreeMap::new();
        for (action_id, chords) in bound {
            let chords = chords.as_array().ok_or_else(|| format!("{id}: the keys of '{action_id}' are not a list"))?;
            keys.insert(action_id.clone(), chords.iter().map(parse_chord).collect::<Result<_, _>>()?);
        }
        Ok(Self { id: id.into(), name: text("name").unwrap_or(id).into(), base: base.into(), keys })
    }

    pub fn to_json(&self) -> String {
        let chord = |chord: &KeyChord| {
            let mut object = serde_json::Map::new();
            for (field, value) in [("code", &chord.code), ("key", &chord.key)] {
                if let Some(value) = value {
                    object.insert(field.into(), json!(value));
                }
            }
            for (field, on) in [("shift", chord.shift), ("ctrl", chord.ctrl), ("alt", chord.alt), ("tab", chord.tab)] {
                if on {
                    object.insert(field.into(), json!(true));
                }
            }
            Value::Object(object)
        };
        let keys: serde_json::Map<String, Value> = self.keys.iter().map(|(id, chords)| (id.clone(), chords.iter().map(chord).collect())).collect();
        format!("{:#}\n", json!({ "name": self.name, "base": self.base, "keys": keys }))
    }

    /// Gives `action_id` these keys; the other functions the layout binds itself lose them.
    pub fn bind(&mut self, action_id: &str, chords: Vec<KeyChord>) {
        for (other, bound) in &mut self.keys {
            if other != action_id {
                bound.retain(|chord| !chords.iter().any(|new| new.same_press(chord)));
            }
        }
        self.keys.insert(action_id.into(), chords);
    }
}

impl KeyChord {
    /// The physical or named key of the chord, one name for `code` and `key` ("m" is "KeyM").
    fn press(&self) -> String {
        if let Some(code) = &self.code {
            return code.clone();
        }
        let key = self.key.as_deref().unwrap_or_default();
        match key {
            " " => "Space".into(),
            "[" => "BracketLeft".into(),
            "]" => "BracketRight".into(),
            "'" => "Quote".into(),
            _ if key.len() == 1 && key.as_bytes()[0].is_ascii_alphabetic() => format!("Key{}", key.to_ascii_uppercase()),
            _ if key.len() == 1 && key.as_bytes()[0].is_ascii_digit() => format!("Digit{key}"),
            _ => key.into(),
        }
    }

    /// Whether both are the same press of the keyboard.
    pub fn same_press(&self, other: &Self) -> bool {
        (self.shift, self.ctrl, self.alt, self.tab) == (other.shift, other.ctrl, other.alt, other.tab) && self.press().eq_ignore_ascii_case(&other.press())
    }
}

/// `scopes` with the keys of `layout` over them.
fn over(scopes: &Scopes, layout: &KeyLayout) -> Scopes {
    let mut out = scopes.clone();
    for (scope_id, scope) in &mut out {
        let edited = EDIT_SCOPES.contains(&scope_id.as_str());
        let own: Vec<(&String, &Vec<KeyChord>)> = layout.keys.iter().filter(|(id, _)| scope.contains_key(*id) && (edited || EVERYWHERE.contains(&id.as_str()))).collect();
        for (action_id, chords) in scope.iter_mut() {
            if !own.iter().any(|(id, _)| *id == action_id) {
                chords.retain(|chord| !own.iter().any(|(_, taken)| taken.iter().any(|new| new.same_press(chord))));
            }
        }
        for (action_id, chords) in own {
            scope.insert(action_id.clone(), chords.clone());
        }
    }
    out
}

impl ShortcutCatalog {
    /// The catalog with `layout` as one more preset, the active one.
    pub fn with_layout(&self, layout: &KeyLayout) -> Result<Self, String> {
        let mut out = self.clone();
        out.add_layout(layout)?;
        out.active_preset = layout.id.clone();
        Ok(out)
    }

    pub(super) fn add_layout(&mut self, layout: &KeyLayout) -> Result<(), String> {
        let base = self.presets.get(&layout.base).ok_or_else(|| format!("layout '{}' stands on '{}', which is not there", layout.id, layout.base))?;
        // A function a newer or older QNC does not have is left out, never a reason to lose the rest.
        let preset = ShortcutPreset { preset_id: layout.id.clone(), name: layout.name.clone(), description: String::new(), scopes: over(&base.scopes, layout) };
        self.presets.insert(layout.id.clone(), preset);
        Ok(())
    }

    /// The functions a key can be given to, in the groups of the keyboard overview; those of no
    /// group last, under an empty title.
    pub fn bindable(&self) -> Vec<(String, Vec<String>)> {
        let mut rest: Vec<String> = EDIT_SCOPES[..4].iter().filter_map(|scope| self.scope_bindings(scope)).flat_map(|scope| scope.keys().cloned()).collect();
        rest.sort();
        rest.dedup();
        let mut groups = Vec::new();
        for group in &self.help.groups {
            let actions: Vec<String> = group.actions.iter().filter(|id| rest.contains(id)).cloned().collect();
            rest.retain(|id| !actions.contains(id));
            groups.push((group.title.clone(), actions));
        }
        rest.sort_by_key(|id| self.label(id).to_lowercase());
        groups.push((String::new(), rest));
        groups.retain(|(_, actions)| !actions.is_empty());
        groups
    }

    pub fn label(&self, action_id: &str) -> String {
        self.actions.get(action_id).map_or_else(|| action_id.to_string(), |action| action.label.clone())
    }

    /// The keys of `action_id` in the active layout, of every form that has it, each once.
    pub fn keys_of(&self, action_id: &str) -> Vec<KeyChord> {
        let mut out: Vec<KeyChord> = Vec::new();
        for chord in EDIT_SCOPES[..4].iter().filter_map(|scope| self.scope_bindings(scope)?.get(action_id)).flatten() {
            if !out.iter().any(|seen| seen.same_press(chord)) {
                out.push(chord.clone());
            }
        }
        out
    }

    /// The functions that hold `chord` where `action_id` has its key.
    pub fn holders(&self, action_id: &str, chord: &KeyChord) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for scope in EDIT_SCOPES[..4].iter().filter_map(|scope| self.scope_bindings(scope)).filter(|scope| scope.contains_key(action_id)) {
            out.extend(scope.iter().filter(|(id, chords)| *id != action_id && chords.iter().any(|held| held.same_press(chord))).map(|(id, _)| id.clone()));
        }
        out.sort();
        out.dedup();
        out
    }
}
