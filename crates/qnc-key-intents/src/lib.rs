//! The keys of one frame as catalog action ids (user rule 2026-09-30: everything is a
//! block; moved out of the Ingest and editorial forms, which had the same loop). Input
//! goes through the external keyboard catalog only: key -> catalog -> action id; the
//! caller turns each id into its own intent.

use eframe::egui;
use std::sync::Arc;

use qnc_key_preset::Chosen;
use qnc_keyboard_shortcut::{KeyLayout, ShortcutCatalog};

/// The catalog scope of the source timeline: its keys are its own on every form.
pub use qnc_timeline_model::SOURCE_TIMELINE_SCOPE;

/// What the keys follow (a preset, or the user's own layout), read in the background once per process
/// (the QNC root of this process; none without one).
fn followed() -> Option<Chosen> {
    static WATCHER: std::sync::OnceLock<Option<qnc_key_preset::KeyPresetWatcher>> =
        std::sync::OnceLock::new();
    WATCHER
        .get_or_init(|| qnc_dev_diagnostics::locate_qnc_root().map(qnc_key_preset::KeyPresetWatcher::start))
        .as_ref()?
        .chosen()
}

/// The catalog with the keys `chosen` says, kept between frames until the choice or the layout
/// changes; `None` when they are the catalog's own.
fn in_layout(ctx: &egui::Context, catalog: &ShortcutCatalog, chosen: Option<Chosen>) -> Option<Arc<ShortcutCatalog>> {
    let chosen = chosen.filter(|chosen| !matches!(chosen, Chosen::Preset(id) if *id == catalog.active_preset))?;
    let id = egui::Id::new("qnc-key-intents-layout");
    if let Some((kept, made)) = ctx.data(|data| data.get_temp::<(Chosen, Option<Arc<ShortcutCatalog>>)>(id)) {
        if kept == chosen {
            return made;
        }
    }
    let made = match &chosen {
        Chosen::Preset(id) => catalog.presets.contains_key(id).then(|| ShortcutCatalog { active_preset: id.clone(), ..catalog.clone() }),
        Chosen::Layout { id, text } => KeyLayout::from_json(id, text)
            .and_then(|layout| catalog.with_layout(&layout))
            .map_err(|error| qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("keyboard layout: {error}")))
            .ok(),
    }
    .map(Arc::new);
    ctx.data_mut(|data| data.insert_temp(id, (chosen, made.clone())));
    made
}

/// The action ids of this frame's keys, in order: first every press of `play_action`
/// in the first scope (taken out of the input, so nothing else sees it), then for every
/// key the actions of `scopes`, each action once per key. The keyboard overview
/// (`toggle_cheatsheet`) is opened and drawn here, so every board has it. The keys are
/// those of the preset the active project chose (Project, Advanced), for every form.
pub fn action_ids(
    ctx: &egui::Context,
    catalog: &ShortcutCatalog,
    scopes: &[&str],
    play_action: &str,
) -> Vec<String> {
    action_ids_in(ctx, catalog, None, scopes, play_action)
}

/// Like [`action_ids`], with the scope of the panel that has the keyboard first: a key it
/// knows is that panel's only (user 2026-10-17: the source timeline has its own keys, the
/// same in every form; Escape there drops its taken lane or mark, not the form's browser).
/// A key the panel's scope does not know goes to `scopes` as before.
pub fn action_ids_in(
    ctx: &egui::Context,
    catalog: &ShortcutCatalog,
    focused: Option<&str>,
    scopes: &[&str],
    play_action: &str,
) -> Vec<String> {
    qnc_key_focus::keep_keys(ctx); // a focused button would take every key (Tab, Space, I/O)
    let chosen = in_layout(ctx, catalog, followed());
    let catalog = chosen.as_deref().unwrap_or(catalog);
    let mut ids = Vec::new();
    if let Some(first) = scopes.first() {
        let presses = qnc_keyboard_shortcut::consume_egui_action_presses(ctx, catalog, first, play_action);
        ids.extend(std::iter::repeat_n(play_action.to_string(), presses));
    }
    for event in qnc_keyboard_shortcut::egui_shortcut_events(ctx) {
        let mut this_key: Vec<String> = Vec::new();
        let own = focused.map(|scope| catalog.action_ids_for_event(scope, &event)).unwrap_or_default();
        let scopes: &[&str] = if own.is_empty() { scopes } else { focused.as_slice() };
        for scope in scopes {
            for action_id in catalog.action_ids_for_event(scope, &event) {
                if !this_key.iter().any(|seen| seen == action_id) {
                    this_key.push(action_id.to_string());
                }
            }
        }
        ids.extend(this_key);
    }
    let toggled = ids.iter().any(|id| id == qnc_key_cheatsheet::TOGGLE_ACTION);
    ids.retain(|id| id != qnc_key_cheatsheet::TOGGLE_ACTION);
    qnc_key_cheatsheet::show(ctx, catalog, scopes, toggled);
    ids
}

#[cfg(test)]
mod preset_tests {
    use super::*;

    #[test]
    fn the_keys_follow_the_preset_the_project_chose() {
        let catalog = ShortcutCatalog::from_json_str(include_str!("../../../contracts/qnc-keyboard-shortcuts.json")).unwrap();
        let ctx = egui::Context::default();
        let preset = |id: &str| in_layout(&ctx, &catalog, Some(Chosen::Preset(id.into())));
        assert_eq!(preset("resolve").unwrap().active_preset, "resolve");
        assert!(preset(&catalog.active_preset).is_none(), "the catalog's own preset");
        assert!(preset("no-such-preset").is_none(), "an unknown preset keeps the catalog");
        assert!(in_layout(&ctx, &catalog, None).is_none());
        let layout = |key: &str| Chosen::Layout { id: "own-x".into(), text: format!(r#"{{"name":"X","base":"resolve","keys":{{"mark_in":[{{"code":"{key}"}}]}}}}"#) };
        let reads = |key: &str| in_layout(&ctx, &catalog, Some(layout(key))).unwrap().keys_of("mark_in")[0].display();
        assert_eq!((reads("KeyQ"), reads("KeyX")), ("Q".to_string(), "X".to_string()), "a changed layout holds at once");
    }
}
