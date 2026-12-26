//! QNC-AI Settings, tab User, the group of the keys (user 2026-12-26: "moras omoguciti gradnju
//! korisnickih sortkata... ako je netko navikao na sortkate neke druge aplikacije, treba povezati
//! funkcije"; "qnc ce imati svoj zakljucan raspored, na osnovu njega moze napraviti svoj"). The user
//! chooses a layout; the catalog's (QNC, the other editing programs) are locked, a layout of the
//! user's own is made on any of them and there a function is given the key that is pressed. It only
//! draws and asks: the layouts are `qnc-keyboard-shortcut`'s, their files `qnc-key-preset`'s.

use std::{path::Path, time::{Duration, Instant}};

use eframe::egui;
use qnc_keyboard_shortcut::{take_pressed_chord, KeyChord, KeyLayout, ShortcutCatalog};
use qnc_settings_block::Pen;
use qnc_wizard_text::{fill, text};

/// How often the user's layouts are read again.
const READ_EVERY: Duration = Duration::from_secs(1);

/// A function that waits for its key.
#[derive(Clone)]
struct Asked {
    action_id: String,
    /// The key joins those the function has, else it takes their place.
    more: bool,
    /// The key pressed that other functions hold, and which: it waits for the user's word.
    held: Option<(KeyChord, Vec<String>)>,
}

#[derive(Clone, Default)]
struct State {
    read: Option<Instant>,
    own: Vec<KeyLayout>,
    name: String,
    find: String,
    without: bool,
    deleting: bool,
    asked: Option<Asked>,
    said: Option<Result<String, String>>,
}

/// Draws the group into `ui`; `order` names the catalog's layouts shown first.
pub fn show(ui: &mut egui::Ui, root: &Path, pen: &Pen, catalog: &ShortcutCatalog, order: &[String]) {
    let id = egui::Id::new(("qnc-keyboard-view", root.to_string_lossy().to_string()));
    let mut state = ui.ctx().data_mut(|data| data.get_temp::<State>(id)).unwrap_or_default();
    if state.read.is_none_or(|read| read.elapsed() >= READ_EVERY) {
        let (files, mut errors) = qnc_key_preset::layouts(root);
        state.own.clear();
        for (id, text) in files {
            match KeyLayout::from_json(&id, &text) {
                Ok(layout) => state.own.push(layout),
                Err(error) => errors.push(error),
            }
        }
        state.own.sort_by_key(|layout| layout.name.to_lowercase());
        state.read = Some(Instant::now());
        if let Some(error) = errors.into_iter().next() {
            state.said = Some(Err(error));
        }
    }
    pen.title(ui, "keyboard.title", "keyboard.hint");
    let mut choices: Vec<(String, String)> = catalog.preset_choices(order).into_iter().map(|(id, name)| (id, fill("keyboard.locked", &[("name", &name)]))).collect();
    choices.extend(state.own.iter().map(|layout| (layout.id.clone(), layout.name.clone())));
    let mut current = qnc_key_preset::user_preset(root).filter(|id| choices.iter().any(|(choice, _)| choice == id)).unwrap_or_else(|| catalog.active_preset.clone());
    if let Some(chosen) = pen.choice(ui, &text("keyboard.layout"), "qnc_keyboard_layout", &current, &choices) {
        choose(root, &chosen, &mut state);
        current = chosen;
    }
    let own = state.own.iter().position(|layout| layout.id == current);
    new_layout(ui, root, pen, catalog, &current, own, &mut state);
    if let Some(at) = own {
        delete(ui, root, pen, catalog, at, &mut state);
    }
    pen.said(ui, &state.said);
    let own = own.filter(|at| state.own.get(*at).is_some_and(|layout| layout.id == current));
    let shown = match own {
        Some(at) => catalog.with_layout(&state.own[at]),
        None => Ok(ShortcutCatalog { active_preset: current, ..catalog.clone() }),
    };
    match shown {
        Ok(shown) => functions(ui, root, pen, &shown, own, &mut state),
        Err(error) => pen.said(ui, &Some(Err(error))),
    }
    ui.ctx().data_mut(|data| data.insert_temp(id, state));
}

fn choose(root: &Path, id: &str, state: &mut State) {
    (state.asked, state.deleting) = (None, false);
    state.said = qnc_key_preset::choose_preset(root, id).err().map(Err);
}

/// The row that makes a layout of the user's own on the one chosen.
fn new_layout(ui: &mut egui::Ui, root: &Path, pen: &Pen, catalog: &ShortcutCatalog, current: &str, own: Option<usize>, state: &mut State) {
    let mut make = false;
    let named = !state.name.trim().is_empty();
    pen.row(ui, &text("keyboard.new"), |ui, row| {
        row.input(ui, &mut state.name, row.width, &text("keyboard.new_hint"));
    }, |ui, buttons| make = buttons.primary(ui, &text("keyboard.make"), named));
    if !make {
        return;
    }
    // A copy of the user's own layout stands on what that one stands on and has its keys.
    let from = own.map(|at| state.own[at].clone()).unwrap_or_else(|| KeyLayout { base: current.to_string(), ..Default::default() });
    let base = if catalog.presets.contains_key(&from.base) { from.base.clone() } else { catalog.active_preset.clone() };
    let made = qnc_key_preset::new_id(root, &state.name).and_then(|id| {
        let layout = KeyLayout { id, name: state.name.trim().into(), base, ..from };
        qnc_key_preset::save_layout(root, &layout.id, &layout.to_json()).map(|()| layout.id)
    });
    match made {
        Ok(id) => {
            choose(root, &id, state);
            state.name.clear();
            state.read = None;
            ui.ctx().request_repaint();
        }
        Err(error) => state.said = Some(Err(error)),
    }
}

/// The row that deletes the user's own layout, at the second press; the keys are then those it stood on.
fn delete(ui: &mut egui::Ui, root: &Path, pen: &Pen, catalog: &ShortcutCatalog, at: usize, state: &mut State) {
    let layout = state.own[at].clone();
    let base = catalog.presets.get(&layout.base).map_or(layout.base.clone(), |preset| preset.name.clone());
    let mut pressed = false;
    pen.row(ui, &text("keyboard.own"), |ui, row| row.words(ui, &fill("keyboard.stands_on", &[("name", &base)])), |ui, buttons| {
        pressed = buttons.action(ui, &text(if state.deleting { "keyboard.delete_sure" } else { "keyboard.delete" }));
    });
    if !pressed {
        return;
    }
    if !state.deleting {
        state.deleting = true;
        return;
    }
    match qnc_key_preset::delete_layout(root, &layout.id) {
        Ok(()) => {
            choose(root, &layout.base, state);
            state.own.remove(at);
        }
        Err(error) => state.said = Some(Err(error)),
    }
}

/// The functions with their keys; in the user's own layout (`own`) each can be given another.
fn functions(ui: &mut egui::Ui, root: &Path, pen: &Pen, shown: &ShortcutCatalog, own: Option<usize>, state: &mut State) {
    if own.is_none() {
        state.asked = None;
        pen.hint(ui, &text("keyboard.locked_hint"));
    }
    let before = own.map(|at| state.own[at].clone());
    listen(ui, shown, own, state);
    pen.row(ui, &text("keyboard.find"), |ui, row| {
        let wide = row.width * 0.6;
        row.input(ui, &mut state.find, wide, &text("keyboard.find_hint"));
        row.check_muted(ui, &mut state.without, &text("keyboard.without"));
    }, |_, _| {});
    let rows = ((ui.clip_rect().bottom() - ui.cursor().top()) / pen.rows_height(ui, 1.0) - 1.0).max(8.0);
    let find = state.find.trim().to_lowercase();
    pen.list(ui, "qnc-keyboard-functions", rows, |ui, pen| {
        for (title, actions) in shown.bindable() {
            let found: Vec<(String, String, String)> = actions
                .into_iter()
                .map(|id| (shown.label(&id), said(&shown.keys_of(&id)), id))
                .filter(|(label, keys, _)| (find.is_empty() || label.to_lowercase().contains(&find) || keys.to_lowercase() == find) && (!state.without || keys.is_empty()))
                .collect();
            if found.is_empty() {
                continue;
            }
            pen.heading(ui, if title.is_empty() { text("keyboard.other") } else { title }.as_str());
            for (label, keys, action_id) in found {
                function(ui, pen, shown, own, state, (&action_id, &label, &keys));
            }
        }
    });
    let Some((at, before)) = own.zip(before) else { return };
    if state.own[at] != before {
        state.said = qnc_key_preset::save_layout(root, &state.own[at].id, &state.own[at].to_json()).err().map(Err);
        if state.said.is_some() {
            state.own[at] = before; // what is shown is what is written
        }
    }
}

/// The keys as they are read: `Ctrl+Z / Y`.
fn said(chords: &[KeyChord]) -> String {
    chords.iter().map(KeyChord::read).collect::<Vec<_>>().join(" / ")
}

/// One function: its keys, what it does, and the button that asks for its key; while it is asked,
/// what else can be done with its keys under it.
fn function(ui: &mut egui::Ui, pen: &Pen, shown: &ShortcutCatalog, own: Option<usize>, state: &mut State, (action_id, label, keys): (&str, &str, &str)) {
    let asked = state.asked.clone().filter(|asked| asked.action_id == action_id);
    let keys = match &asked {
        Some(Asked { held: Some((chord, _)), .. }) => chord.read(),
        Some(_) => text("keyboard.press"),
        None if keys.is_empty() => text("keyboard.none"),
        None => keys.to_string(),
    };
    let mut change = false;
    pen.row(ui, &keys, |ui, row| row.words(ui, label), |ui, buttons| {
        if own.is_some() {
            change = buttons.action(ui, &text(if asked.is_some() { "keyboard.leave" } else { "keyboard.change" }));
        }
    });
    let Some(at) = own else { return };
    if change {
        state.asked = asked.is_none().then(|| Asked { action_id: action_id.into(), more: false, held: None });
        return;
    }
    let Some(asked) = asked else { return };
    pen.row(ui, "", |ui, row| match &asked.held {
        Some((chord, holders)) => {
            if row.action(ui, &text("keyboard.take")) {
                bind(state, at, shown, &asked, chord.clone());
            }
            let holders: Vec<String> = holders.iter().map(|id| shown.label(id)).collect();
            row.words(ui, &fill("keyboard.held", &[("function", &holders.join(", "))]));
        }
        None => {
            let mut more = asked.more;
            if row.check(ui, &mut more, &text("keyboard.more")) {
                state.asked = Some(Asked { more, ..asked.clone() });
            }
            if row.action(ui, &text("keyboard.remove")) {
                state.own[at].bind(action_id, Vec::new());
                state.asked = None;
            }
            if state.own[at].keys.contains_key(action_id) && row.action(ui, &text("keyboard.restore")) {
                state.own[at].keys.remove(action_id);
                state.asked = None;
            }
        }
    }, |_, _| {});
}

/// The key pressed for the function that waits: Escape leaves it as it was, a key that another
/// function has waits for the user's word, any other is the function's.
fn listen(ui: &egui::Ui, shown: &ShortcutCatalog, own: Option<usize>, state: &mut State) {
    let (Some(at), Some(asked)) = (own, state.asked.clone()) else { return };
    // Nothing else may hold the keyboard: a key for a function is not typed into a field.
    ui.ctx().memory_mut(|memory| if let Some(focused) = memory.focused() { memory.surrender_focus(focused) });
    let chord = match take_pressed_chord(ui.ctx()) {
        None => return,
        Some(Err(())) => return state.said = Some(Err(text("keyboard.system"))),
        Some(Ok(chord)) => chord,
    };
    state.said = None;
    if chord.code.as_deref() == Some("Escape") {
        state.asked = None;
        return;
    }
    let holders = shown.holders(&asked.action_id, &chord);
    if holders.is_empty() {
        bind(state, at, shown, &asked, chord);
    } else {
        state.asked = Some(Asked { held: Some((chord, holders)), ..asked });
    }
}

fn bind(state: &mut State, at: usize, shown: &ShortcutCatalog, asked: &Asked, chord: KeyChord) {
    let mut chords = if asked.more { shown.keys_of(&asked.action_id) } else { Vec::new() };
    if !chords.iter().any(|had| had.same_press(&chord)) {
        chords.push(chord);
    }
    state.own[at].bind(&asked.action_id, chords);
    state.asked = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    const CATALOG: &str = include_str!("../../../contracts/qnc-keyboard-shortcuts.json");

    fn press(ctx: &egui::Context, shown: &ShortcutCatalog, state: &mut State, key: &str) {
        let key = egui::Key::from_name(key).unwrap();
        let events = vec![egui::Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers: Default::default() }];
        let mut events = Some(events);
        let _ = ctx.run(egui::RawInput { events: events.take().unwrap(), ..Default::default() }, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| listen(ui, shown, Some(0), state));
        });
    }

    #[test]
    fn a_free_key_is_the_function_s_and_a_held_one_waits_for_the_user() {
        let catalog = ShortcutCatalog::from_json_str(CATALOG).unwrap();
        let ctx = egui::Context::default();
        let mut state = State { own: vec![KeyLayout { id: "own-x".into(), name: "X".into(), base: "default".into(), ..Default::default() }], ..Default::default() };
        let ask = || Some(Asked { action_id: "mark_in".into(), more: false, held: None });
        state.asked = ask();
        press(&ctx, &catalog, &mut state, "F8");
        assert!(state.asked.is_none());
        let shown = catalog.with_layout(&state.own[0]).unwrap();
        assert_eq!(said(&shown.keys_of("mark_in")), "F8");
        state.asked = ask();
        press(&ctx, &shown, &mut state, "M");
        assert_eq!(state.asked.as_ref().unwrap().held.as_ref().unwrap().1, ["add_marker"], "M is the marker's");
        assert_eq!(said(&catalog.with_layout(&state.own[0]).unwrap().keys_of("mark_in")), "F8", "nothing changes without the user's word");
        press(&ctx, &shown, &mut state, "Escape");
        assert!(state.asked.is_none());
    }
}
