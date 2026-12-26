mod keys;
mod layout;

use std::collections::HashMap;

use eframe::egui;
use serde_json::Value;

pub use layout::KeyLayout;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutEvent {
    pub code: Option<String>,
    pub key: Option<String>,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    /// Tab held with the key (user 2026-11-15: Tab + an arrow chooses the panel).
    pub tab: bool,
    pub text_input_reserved: bool,
}

impl ShortcutEvent {
    pub fn code(code: impl Into<String>) -> Self {
        Self {
            code: Some(code.into()),
            key: None,
            shift: false,
            ctrl: false,
            alt: false,
            tab: false,
            text_input_reserved: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyChord {
    pub code: Option<String>,
    pub key: Option<String>,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    /// Tab held with the key, as a modifier (user 2026-11-15); Tab pressed alone stays a key.
    pub tab: bool,
}

impl KeyChord {
    pub fn display(&self) -> String {
        let mut parts = Vec::new();
        if self.tab {
            parts.push("Tab");
        }
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }

        let key = match (self.code.as_deref(), self.key.as_deref()) {
            (Some(code), _) => keys::label(code),
            (None, Some(key)) => key.to_string(),
            (None, None) => "?".to_string(),
        };
        parts.push(&key);
        parts.join("+")
    }

    /// The chord for a person to read: arrows, the space bar and digits as they are called.
    pub fn read(&self) -> String {
        let text = self
            .display()
                .replace("Digit", "")
                .replace("ArrowLeft", "⏴")
                .replace("ArrowRight", "⏵")
                .replace("ArrowUp", "⏶")
                .replace("ArrowDown", "⏷");
            let text = match text.rsplit_once('+') {
                Some((mods, key)) if key.chars().count() == 1 => format!("{mods}+{}", key.to_uppercase()),
                _ if text.chars().count() == 1 => text.to_uppercase(),
                _ => text,
            };
            let text = if text.ends_with(' ') { format!("{}Space", text.trim_end()) } else { text };
        text
    }

    pub fn matches(&self, event: &ShortcutEvent) -> bool {
        if event.text_input_reserved {
            return false;
        }
        if self.shift != event.shift || self.ctrl != event.ctrl || self.alt != event.alt || self.tab != event.tab {
            return false;
        }
        if let (Some(chord_code), Some(event_code)) = (self.code.as_deref(), event.code.as_deref())
        {
            if chord_code.eq_ignore_ascii_case(event_code) {
                return true;
            }
        }
        if let (Some(chord_key), Some(event_key)) = (self.key.as_deref(), event.key.as_deref()) {
            if chord_key.eq_ignore_ascii_case(event_key) {
                return true;
            }
        }
        false
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutAction {
    pub action_id: String,
    pub label: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShortcutPreset {
    pub preset_id: String,
    pub name: String,
    pub description: String,
    pub scopes: HashMap<String, HashMap<String, Vec<KeyChord>>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutCatalog {
    pub version: i64,
    pub active_preset: String,
    pub actions: HashMap<String, ShortcutAction>,
    pub presets: HashMap<String, ShortcutPreset>,
    /// The keyboard overview of the catalog (`help`): what the modifiers mean and which
    /// actions belong together. Empty when the catalog has none.
    pub help: ShortcutHelp,
}

/// One rule of the overview: a kind of key and what it means everywhere.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HelpRule {
    pub keys: String,
    pub meaning: String,
}

/// One table of the overview: a title and its actions, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HelpGroup {
    pub title: String,
    pub actions: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShortcutHelp {
    pub rules: Vec<HelpRule>,
    pub groups: Vec<HelpGroup>,
}

impl ShortcutCatalog {
    /// The presets to choose from, `(id, name)`: the ones named in `order` first in that
    /// order, then the rest by id; a preset without a name shows its id.
    pub fn preset_choices(&self, order: &[String]) -> Vec<(String, String)> {
        let named = |id: &String, preset: &ShortcutPreset| {
            let name = if preset.name.trim().is_empty() { id.clone() } else { preset.name.clone() };
            (id.clone(), name)
        };
        let mut choices: Vec<_> = order
            .iter()
            .filter_map(|id| self.presets.get(id).map(|preset| named(id, preset)))
            .collect();
        let mut rest: Vec<_> = self
            .presets
            .iter()
            .filter(|(id, _)| !order.contains(id))
            .map(|(id, preset)| named(id, preset))
            .collect();
        rest.sort_by(|a, b| a.0.cmp(&b.0));
        choices.extend(rest);
        choices
    }

    pub fn from_json_str(contents: &str) -> Result<Self, String> {
        let mut value = serde_json::from_str::<Value>(contents)
            .map_err(|err| format!("invalid keyboard shortcut JSON: {err}"))?;
        qnc_ui_text::host()?.resolve(&mut value)?;
        let object = value
            .as_object()
            .ok_or_else(|| "keyboard shortcut catalog must be a JSON object".to_string())?;

        let version = object
            .get("version")
            .and_then(Value::as_i64)
            .ok_or_else(|| "keyboard shortcut catalog requires numeric version".to_string())?;
        let active_preset = required_str(object, "active_preset")?.to_string();

        let mut actions = HashMap::new();
        let action_object = object
            .get("actions")
            .and_then(Value::as_object)
            .ok_or_else(|| "keyboard shortcut catalog requires actions object".to_string())?;
        for (action_id, meta) in action_object {
            let label = meta
                .get("label")
                .and_then(Value::as_str)
                .unwrap_or(action_id)
                .to_string();
            actions.insert(
                action_id.clone(),
                ShortcutAction {
                    action_id: action_id.clone(),
                    label,
                },
            );
        }

        let mut presets = HashMap::new();
        let preset_object = object
            .get("presets")
            .and_then(Value::as_object)
            .ok_or_else(|| "keyboard shortcut catalog requires presets object".to_string())?;
        let mut layouts = Vec::new();
        for (preset_id, preset_value) in preset_object {
            if preset_value.get("base").is_some() {
                let layout = KeyLayout::from_value(preset_id, preset_value)?;
                if let Some(unknown) = layout.keys.keys().find(|id| !actions.contains_key(*id)) {
                    return Err(format!("preset '{preset_id}' references unknown action '{unknown}'"));
                }
                layouts.push(layout);
                continue;
            }
            let preset = parse_preset(preset_id, preset_value)?;
            for scope in preset.scopes.values() {
                for action_id in scope.keys() {
                    if !actions.contains_key(action_id) {
                        return Err(format!(
                            "preset '{preset_id}' references unknown action '{action_id}'"
                        ));
                    }
                }
            }
            presets.insert(preset_id.clone(), preset);
        }

        if !presets.contains_key(&active_preset) {
            return Err(format!("active preset '{active_preset}' is not defined"));
        }
        let help = parse_help(object.get("help"), &actions)?;

        let mut catalog = Self {
            version,
            active_preset,
            actions,
            presets,
            help,
        };
        for layout in &layouts {
            catalog.add_layout(layout)?;
        }
        Ok(catalog)
    }

    pub fn action_ids_for_event(&self, scope: &str, event: &ShortcutEvent) -> Vec<&str> {
        let Some(scope_bindings) = self.scope_bindings(scope) else {
            return Vec::new();
        };

        let mut matches = scope_bindings
            .iter()
            .filter_map(|(action_id, chords)| {
                chords
                    .iter()
                    .any(|chord| chord.matches(event))
                    .then_some(action_id.as_str())
            })
            .collect::<Vec<_>>();
        matches.sort_unstable();
        matches.dedup();
        matches
    }

    pub fn chord_hint(&self, scope: &str, action_id: &str) -> Option<String> {
        let scope_bindings = self.scope_bindings(scope)?;
        let chords = scope_bindings.get(action_id)?;
        if chords.is_empty() {
            return None;
        }
        Some(
            chords
                .iter()
                .map(KeyChord::display)
                .collect::<Vec<_>>()
                .join(" / "),
        )
    }

    /// The keys of an action for a person to read: each key once (no `m / M`), the space
    /// bar and digits by name.
    pub fn chord_help(&self, scope: &str, action_id: &str) -> Option<String> {
        let chords = self.scope_bindings(scope)?.get(action_id)?;
        let mut shown: Vec<String> = Vec::new();
        for chord in chords {
            let text = chord.read();
            if !shown.iter().any(|seen| seen.eq_ignore_ascii_case(&text)) {
                shown.push(text);
            }
        }
        (!shown.is_empty()).then(|| shown.join(" / "))
    }

    fn scope_bindings(&self, scope: &str) -> Option<&HashMap<String, Vec<KeyChord>>> {
        self.presets
            .get(&self.active_preset)
            .and_then(|preset| preset.scopes.get(scope))
            .or_else(|| {
                self.presets
                    .get("default")
                    .and_then(|preset| preset.scopes.get(scope))
            })
    }
}

fn parse_preset(preset_id: &str, value: &Value) -> Result<ShortcutPreset, String> {
    let object = value
        .as_object()
        .ok_or_else(|| format!("preset '{preset_id}' must be an object"))?;

    let name = object
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(preset_id)
        .to_string();
    let description = object
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let mut scopes = HashMap::new();
    for (scope_id, scope_value) in object {
        if scope_id == "name" || scope_id == "description" {
            continue;
        }
        let scope_object = scope_value
            .as_object()
            .ok_or_else(|| format!("preset '{preset_id}' scope '{scope_id}' must be an object"))?;
        let mut scope_bindings = HashMap::new();
        for (action_id, bindings_value) in scope_object {
            let bindings = bindings_value.as_array().ok_or_else(|| {
                format!("preset '{preset_id}' action '{action_id}' bindings must be an array")
            })?;
            let mut chords = Vec::new();
            for binding in bindings {
                chords.push(parse_chord(binding)?);
            }
            scope_bindings.insert(action_id.clone(), chords);
        }
        scopes.insert(scope_id.clone(), scope_bindings);
    }

    Ok(ShortcutPreset {
        preset_id: preset_id.to_string(),
        name,
        description,
        scopes,
    })
}

fn parse_chord(value: &Value) -> Result<KeyChord, String> {
    let object = value
        .as_object()
        .ok_or_else(|| "shortcut binding must be an object".to_string())?;
    let code = object
        .get("code")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let key = object
        .get("key")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    if code.is_none() && key.is_none() {
        return Err("shortcut binding requires code or key".to_string());
    }
    Ok(KeyChord {
        code,
        key,
        shift: bool_field(object, "shift")?,
        ctrl: bool_field(object, "ctrl")? || bool_field(object, "ctrlKey")?,
        alt: bool_field(object, "alt")?,
        tab: bool_field(object, "tab")?,
    })
}

fn bool_field(object: &serde_json::Map<String, Value>, field: &str) -> Result<bool, String> {
    match object.get(field) {
        Some(Value::Bool(value)) => Ok(*value),
        Some(_) => Err(format!("shortcut modifier '{field}' must be bool")),
        None => Ok(false),
    }
}

fn required_str<'a>(
    object: &'a serde_json::Map<String, Value>,
    field: &str,
) -> Result<&'a str, String> {
    object
        .get(field)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("missing string field '{field}'"))
}

fn parse_help(value: Option<&Value>, actions: &HashMap<String, ShortcutAction>) -> Result<ShortcutHelp, String> {
    let Some(value) = value else {
        return Ok(ShortcutHelp::default());
    };
    let text = |item: &Value, field: &str| item.get(field).and_then(Value::as_str).unwrap_or_default().to_string();
    let list = |field: &str| value.get(field).and_then(Value::as_array).cloned().unwrap_or_default();
    let rules = list("rules")
        .iter()
        .map(|rule| HelpRule { keys: text(rule, "keys"), meaning: text(rule, "meaning") })
        .collect();
    let mut groups = Vec::new();
    for group in list("groups") {
        let mut ids = Vec::new();
        for id in group.get("actions").and_then(Value::as_array).into_iter().flatten() {
            let id = id.as_str().unwrap_or_default();
            if !actions.contains_key(id) {
                return Err(format!("help group references unknown action '{id}'"));
            }
            ids.push(id.to_string());
        }
        groups.push(HelpGroup { title: text(&group, "title"), actions: ids });
    }
    Ok(ShortcutHelp { rules, groups })
}

pub fn egui_shortcut_events(ctx: &egui::Context) -> Vec<ShortcutEvent> {
    let text_input_reserved = ctx.memory(|memory| memory.focused().is_some());
    let mut tab = TabHold::of_frame(ctx);
    let events = ctx.input(|input| {
        input
            .events
            .iter()
            .filter_map(|event| egui_event_to_shortcut(event, text_input_reserved, &mut tab))
            .collect()
    });
    tab.keep(ctx);
    events
}

/// Tab held as a modifier (user 2026-11-15: Tab + an arrow chooses the panel): a key pressed
/// while Tab is down carries `tab`; Tab itself is a key only when it is let go with no other
/// key pressed while it was down, so Tab alone still goes on to the next panel.
#[derive(Clone, Copy)]
struct TabHold {
    down: bool,
    used: bool,
}

impl TabHold {
    const ID: &'static str = "qnc-keyboard-tab-hold";

    /// The hold as the frame began: what the last frame left (the same however often a frame
    /// asks for its keys).
    fn of_frame(ctx: &egui::Context) -> Self {
        let frame = ctx.cumulative_pass_nr();
        let start = egui::Id::new((Self::ID, "start"));
        let end = egui::Id::new((Self::ID, "end"));
        let (down, used) = match ctx.data(|data| data.get_temp::<(u64, bool, bool)>(start)) {
            Some((at, down, used)) if at == frame => (down, used),
            _ => ctx.data(|data| data.get_temp::<(bool, bool)>(end)).unwrap_or((false, false)),
        };
        ctx.data_mut(|data| data.insert_temp(start, (frame, down, used)));
        Self { down, used }
    }

    /// The hold after this frame's keys: the next frame starts from it.
    fn keep(self, ctx: &egui::Context) {
        ctx.data_mut(|data| data.insert_temp(egui::Id::new((Self::ID, "end")), (self.down, self.used)));
    }
}

/// The key pressed this frame, for a caller that asks which key to bind: taken out of the input, so
/// nothing else does it. `Err`: the copy, cut and paste keys, which the system keeps for the texts.
pub fn take_pressed_chord(ctx: &egui::Context) -> Option<Result<KeyChord, ()>> {
    if ctx.input(|input| input.events.iter().any(|event| matches!(event, egui::Event::Copy | egui::Event::Cut | egui::Event::Paste(_)))) {
        return Some(Err(()));
    }
    let pressed = egui_shortcut_events(ctx).into_iter().next()?;
    ctx.input_mut(|input| input.events.retain(|event| !matches!(event, egui::Event::Key { .. } | egui::Event::Text(_))));
    let ShortcutEvent { code, key, shift, ctrl, alt, tab, .. } = pressed;
    let key = if code.is_some() { None } else { key };
    Some(Ok(KeyChord { code, key, shift, ctrl, alt, tab }))
}

/// Whether a key of `action_id` was pressed while a text field holds the keyboard. The
/// catalog keeps every key from a focused field; a form's own field keys (the next field)
/// are asked for here, as if no field held it.
pub fn pressed_while_typing(ctx: &egui::Context, catalog: &ShortcutCatalog, scope: &str, action_id: &str) -> bool {
    ctx.wants_keyboard_input()
        && egui_shortcut_events(ctx).into_iter().any(|event| {
            let free = ShortcutEvent { text_input_reserved: false, ..event };
            catalog.action_ids_for_event(scope, &free).contains(&action_id)
        })
}

pub fn consume_egui_action_presses(
    ctx: &egui::Context,
    catalog: &ShortcutCatalog,
    scope: &str,
    action_id: &str,
) -> usize {
    let text_input_reserved = ctx.memory(|memory| memory.focused().is_some());
    let mut tab = TabHold::of_frame(ctx);
    ctx.input_mut(|input| {
        let mut consumed = 0usize;
        input.events.retain(|event| {
            let consume = egui_event_to_shortcut(event, text_input_reserved, &mut tab).is_some_and(|event| {
                catalog
                    .action_ids_for_event(scope, &event)
                    .into_iter()
                    .any(|candidate| candidate == action_id)
            });
            if consume {
                consumed += 1;
            }
            !consume
        });
        consumed
    })
}

fn egui_event_to_shortcut(event: &egui::Event, text_input_reserved: bool, tab: &mut TabHold) -> Option<ShortcutEvent> {
    let egui::Event::Key { key, physical_key, pressed, repeat, modifiers, .. } = event else {
        return None;
    };
    let shortcut = |held: bool| ShortcutEvent {
        code: keys::code_of(key, physical_key.as_ref()),
        key: keys::key_name(key),
        shift: modifiers.shift,
        ctrl: modifiers.ctrl || modifiers.command,
        alt: modifiers.alt,
        tab: held,
        text_input_reserved,
    };
    match (key, *pressed, *repeat) {
        // Tab down: a modifier until it is let go.
        (egui::Key::Tab, true, false) => {
            *tab = TabHold { down: true, used: false };
            None
        }
        // Tab let go with no key pressed while it was down: Tab pressed alone.
        (egui::Key::Tab, false, _) => {
            let alone = tab.down && !tab.used;
            *tab = TabHold { down: false, used: false };
            alone.then(|| shortcut(false))
        }
        (_, true, false) => {
            tab.used |= tab.down;
            Some(shortcut(tab.down))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> ShortcutCatalog {
        ShortcutCatalog::from_json_str(include_str!(
            "../../../contracts/qnc-keyboard-shortcuts.json"
        ))
        .expect("valid QNC keyboard catalog")
    }

    #[test]
    fn loads_existing_qnc_v4_catalog_copy() {
        let catalog = catalog();
        assert_eq!(catalog.version, 1);
        assert_eq!(catalog.active_preset, "default");
        assert!(catalog.actions.len() >= 40);
        assert!(catalog.presets.len() >= 6);
    }

    #[test]
    fn resolves_play_pause_from_catalog() {
        let catalog = catalog();
        let actions = catalog.action_ids_for_event("storyboard", &ShortcutEvent::code("Space"));
        assert!(actions.contains(&"play_pause"));
    }

    #[test]
    fn resolves_mark_in_from_catalog_code() {
        let catalog = catalog();
        let actions = catalog.action_ids_for_event("storyboard", &ShortcutEvent::code("KeyI"));
        assert!(actions.contains(&"mark_in"));
    }

    #[test]
    fn key_i_and_key_o_reach_the_ingest_mark_actions() {
        assert_eq!(
            keys::key_code(&egui::Key::I).as_deref(),
            Some("KeyI")
        );
        assert_eq!(
            keys::key_code(&egui::Key::O).as_deref(),
            Some("KeyO")
        );
        let catalog = catalog();
        assert!(catalog
            .action_ids_for_event("ingest", &ShortcutEvent::code("KeyI"))
            .contains(&"mark_in"));
        assert!(catalog
            .action_ids_for_event("ingest", &ShortcutEvent::code("KeyO"))
            .contains(&"mark_out"));
    }

    #[test]
    fn enter_in_a_typed_field_is_the_next_field_of_the_form() {
        let catalog = catalog();
        let ctx = egui::Context::default();
        let field = egui::Id::new("field");
        let mut text = String::new();
        let frame = |events: Vec<egui::Event>, text: &mut String| {
            let input = egui::RawInput { events, ..Default::default() };
            let mut pressed = false;
            let _ = ctx.run(input, |ctx| {
                pressed = pressed_while_typing(ctx, &catalog, "project", "form_next_field");
                egui::CentralPanel::default().show(ctx, |ui| ui.add(egui::TextEdit::singleline(text).id(field)));
            });
            pressed
        };
        frame(Vec::new(), &mut text);
        ctx.memory_mut(|memory| memory.request_focus(field));
        frame(Vec::new(), &mut text);
        let enter = egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        assert!(frame(vec![enter], &mut text), "Enter in a typed field moves on");
        assert!(!frame(Vec::new(), &mut text), "no key, no move");
    }

    #[test]
    fn text_input_focus_blocks_shortcuts() {
        let catalog = catalog();
        let mut event = ShortcutEvent::code("Space");
        event.text_input_reserved = true;
        assert!(catalog
            .action_ids_for_event("storyboard", &event)
            .is_empty());
    }

    #[test]
    fn egui_adapter_resolves_and_consumes_catalog_action() {
        let catalog = catalog();
        let ctx = egui::Context::default();
        ctx.input_mut(|input| {
            input.events.push(egui::Event::Key {
                key: egui::Key::Space,
                physical_key: Some(egui::Key::Space),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        });

        assert_eq!(
            consume_egui_action_presses(&ctx, &catalog, "ingest", "play_pause"),
            1
        );
        assert!(egui_shortcut_events(&ctx).is_empty());
    }

    #[test]
    fn every_story_catalog_key_reaches_its_action() {
        use egui::Key;
        // Every key of the storyboard and off scopes has an egui key in the tables.
        let known: Vec<(Option<String>, Option<String>)> = Key::ALL
            .iter()
            .map(|key| (keys::key_name(key), keys::key_code(key)))
            .collect();
        let catalog = catalog();
        for (id, preset) in &catalog.presets {
            for (scope, action, chord) in preset.scopes.iter().flat_map(|(scope, actions)| actions.iter().flat_map(move |(action, chords)| chords.iter().map(move |chord| (scope, action, chord)))) {
                let reachable = known.iter().any(|(name, code)| {
                    chord.key.as_ref().is_some_and(|key| name.as_ref().is_some_and(|name| name.eq_ignore_ascii_case(key))) || (chord.code.is_some() && chord.code == *code)
                });
                assert!(reachable, "{id} {scope} {action}: {} never reaches its action", chord.display());
            }
        }
        let ctrl_m = ShortcutEvent {
            code: keys::key_code(&Key::M),
            key: keys::key_name(&Key::M),
            shift: false,
            ctrl: true,
            alt: false,
            tab: false,
            text_input_reserved: false,
        };
        assert_eq!(
            catalog.action_ids_for_event("storyboard", &ctrl_m),
            vec!["select_marker"]
        );
        let delete = ShortcutEvent {
            code: keys::key_code(&Key::Delete),
            key: keys::key_name(&Key::Delete),
            ..ctrl_m
        };
        let delete = ShortcutEvent {
            ctrl: false,
            ..delete
        };
        assert!(catalog
            .action_ids_for_event("storyboard", &delete)
            .contains(&"delete_marker"));
    }
}

#[cfg(test)]
mod backspace_tests {
    /// Locked (user 2026-10-21): in the QNC preset of a story Backspace deletes the last action
    /// (Undo), Shift+Backspace brings it back, Delete removes a taken object, Escape is one action.
    #[test]
    fn backspace_is_undo_and_delete_and_escape_have_one_action_each() {
        let raw: serde_json::Value = serde_json::from_str(include_str!("../../../contracts/qnc-keyboard-shortcuts.json")).unwrap();
        let scope = &raw["presets"]["default"]["storyboard"];
        let has = |action: &str, key: &str, shift: bool| {
            scope[action].as_array().is_some_and(|binds| {
                binds.iter().any(|b| b["key"] == key && b["shift"].as_bool().unwrap_or(false) == shift)
            })
        };
        assert!(has("undo_object", "Backspace", false));
        assert!(has("redo_object", "Backspace", true));
        assert!(has("delete_marker", "Delete", false));
        let on = |key: &str| scope.as_object().unwrap().iter().filter(|(_, binds)| {
            binds.as_array().is_some_and(|b| b.iter().any(|b| b["key"] == key && !b["ctrl"].as_bool().unwrap_or(false) && !b["shift"].as_bool().unwrap_or(false)))
        }).count();
        assert_eq!(on("Escape"), 1, "Escape is clear_focus only");
        assert_eq!(on("Delete"), 1, "Delete is one action");
        assert_eq!(on("Backspace"), 1, "Backspace is Undo only");
    }
}

#[cfg(test)]
mod tab_hold_tests {
    use super::*;

    fn key(key: egui::Key, pressed: bool) -> egui::Event {
        egui::Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers: egui::Modifiers::NONE }
    }

    /// The shortcut events of one frame with `events`.
    fn frame(ctx: &egui::Context, events: Vec<egui::Event>) -> Vec<ShortcutEvent> {
        let mut out = Vec::new();
        // egui may run a second pass without the events: every pass's keys.
        let _ = ctx.run(egui::RawInput { events, ..Default::default() }, |ctx| out.extend(egui_shortcut_events(ctx)));
        out
    }

    #[test]
    fn tab_held_is_a_modifier_of_an_arrow_and_tab_alone_is_still_a_key() {
        let ctx = egui::Context::default();
        assert!(frame(&ctx, vec![key(egui::Key::Tab, true)]).is_empty(), "Tab down waits");
        let arrow = frame(&ctx, vec![key(egui::Key::ArrowLeft, true), key(egui::Key::ArrowLeft, false)]);
        assert_eq!((arrow.len(), arrow[0].tab), (1, true), "an arrow while Tab is down carries it");
        assert!(frame(&ctx, vec![key(egui::Key::Tab, false)]).is_empty(), "Tab let go after an arrow is no key");
        frame(&ctx, vec![key(egui::Key::Tab, true)]);
        let alone = frame(&ctx, vec![key(egui::Key::Tab, false)]);
        assert_eq!((alone.len(), alone[0].key.as_deref(), alone[0].tab), (1, Some("Tab"), false), "Tab alone is Tab");
        let plain = frame(&ctx, vec![key(egui::Key::ArrowLeft, true)]);
        assert!(!plain[0].tab, "an arrow after Tab is plain");
    }
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    fn catalog() -> ShortcutCatalog {
        ShortcutCatalog::from_json_str(include_str!("../../../contracts/qnc-keyboard-shortcuts.json")).unwrap()
    }

    fn chord(json: &str) -> KeyChord {
        parse_chord(&serde_json::from_str(json).unwrap()).unwrap()
    }

    #[test]
    fn a_layout_changes_only_what_it_names_and_a_key_has_one_function() {
        let catalog = catalog();
        let mut mine = KeyLayout { id: "mine".into(), name: "Moj".into(), base: "default".into(), ..Default::default() };
        mine.bind("mark_in", vec![chord(r#"{"code":"KeyM"}"#)]);
        let mut with = catalog.with_layout(&mine).unwrap();
        for scope in ["storyboard", "source_timeline", "ingest"] {
            assert_eq!(with.action_ids_for_event(scope, &ShortcutEvent::code("KeyM")), ["mark_in"], "{scope}: M is taken from the marker");
            assert!(with.action_ids_for_event(scope, &ShortcutEvent::code("KeyI")).is_empty(), "{scope}: I is free");
            assert_eq!(with.action_ids_for_event(scope, &ShortcutEvent::code("KeyO")), ["mark_out"], "{scope}: the rest is QNC's");
        }
        assert_eq!(with.holders("mark_out", &chord(r#"{"code":"KeyM"}"#)), ["mark_in"]);
        mine.bind("mark_out", vec![chord(r#"{"key":"m"}"#)]);
        with = catalog.with_layout(&mine).unwrap();
        assert!(with.keys_of("mark_in").is_empty(), "a key given on is taken from the function that had it");
        assert_eq!(KeyLayout::from_json("mine", &mine.to_json()).unwrap(), mine, "a layout file says the whole layout");
        assert_eq!(catalog.presets["default"], self::catalog().presets["default"], "QNC's own layout stays");
        assert_eq!(with.action_ids_for_event("project_history", &ShortcutEvent::code("ArrowUp")), ["step_prev_part"]);
    }

    #[test]
    fn the_programs_keep_the_keys_a_form_cannot_be_used_without() {
        let catalog = catalog();
        for id in catalog.presets.keys() {
            let mut one = catalog.clone();
            one.active_preset = id.clone();
            for action in one.bindable().into_iter().flat_map(|(_, actions)| actions) {
                assert!(catalog.keys_of(&action).is_empty() || !one.keys_of(&action).is_empty(), "{id}: {action} has no key");
            }
            for (code, action) in [("Escape", "clear_focus"), ("Enter", "activate_focused_item"), ("Space", "play_pause"), ("KeyJ", "shuttle_back"), ("KeyK", "shuttle_stop"), ("KeyL", "shuttle_forward")] {
                let event = ShortcutEvent { key: Some(code.into()), ..ShortcutEvent::code(code) };
                assert_eq!(one.action_ids_for_event("storyboard", &event), [action], "{id}");
            }
        }
    }

    #[test]
    fn a_letter_is_the_one_printed_on_the_key() {
        let catalog = catalog();
        // Ctrl+Z on a Croatian keyboard: the key says Z and stands where the American one has Y.
        let event = egui::Event::Key { key: egui::Key::Z, physical_key: Some(egui::Key::Y), pressed: true, repeat: false, modifiers: egui::Modifiers::CTRL };
        let event = egui_event_to_shortcut(&event, false, &mut TabHold { down: false, used: false }).unwrap();
        assert_eq!(catalog.action_ids_for_event("storyboard", &event), ["undo_object"]);
        // A sign keeps its place: Š is the American [.
        let event = egui::Event::Key { key: egui::Key::OpenBracket, physical_key: Some(egui::Key::OpenBracket), pressed: true, repeat: false, modifiers: Default::default() };
        assert_eq!(egui_event_to_shortcut(&event, false, &mut TabHold { down: false, used: false }).unwrap().code.as_deref(), Some("BracketLeft"));
    }
}
