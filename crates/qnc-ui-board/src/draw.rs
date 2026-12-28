//! Each kind of row with its resource.

use super::*;
use qnc_ui_kit as kit;

pub(super) type Answer = Option<Said>;

pub(super) fn code(code: &str) -> Answer {
    Some(Said { code: code.into(), entry: None })
}

pub(super) fn rows(board: &Board, ui: &mut Ui, rows: &[Row], values: &mut Values, places: &mut Places<'_>) -> Answer {
    let mut said = None;
    for (at, row) in rows.iter().enumerate() {
        if row.when.as_ref().is_some_and(|when| !values.is_on(when)) {
            continue;
        }
        let this = ui.push_id(at, |ui| draw(board, ui, &row.is, values, places)).inner;
        said = said.or(this);
    }
    said
}

pub(super) fn toned(tone: Tone, words: String) -> egui::RichText {
    match tone {
        Tone::Title => kit::title(words),
        Tone::Heading => kit::heading(words),
        Tone::Plain => kit::plain(words),
        Tone::Muted => kit::muted(words),
        Tone::Small => kit::small(words),
        Tone::Error => kit::error(words),
        Tone::Done => kit::done(words),
    }
}

fn draw(board: &Board, ui: &mut Ui, kind: &Kind, values: &mut Values, places: &mut Places<'_>) -> Answer {
    match kind {
        Kind::Words { text, value, tone } => {
            let said = text.as_deref().map(words).or(value.as_deref().map(|value| values.text(value).to_string()));
            ui.label(toned(*tone, said.unwrap_or_default()));
            None
        }
        Kind::Space { size } => {
            ui.add_space(qnc_style::size(size));
            None
        }
        Kind::Rule => {
            kit::rule(ui);
            None
        }
        Kind::Field { value, label, hint, hidden, beside, lines, enter } => {
            let id = board.field(value);
            let mut text = values.text(value).to_string();
            let wants = values.focus.as_deref() == Some(value.as_str());
            let mut field = |ui: &mut Ui, width: f32| {
                let edit = if *lines > 1 { kit::text_area(&mut text).desired_rows(*lines).desired_width(width) } else { kit::row_field(&mut text, width) };
                ui.add(edit.id(id).password(*hidden).hint_text(kit::muted(hint.as_deref().map(words).unwrap_or_default())))
            };
            let width = ui.available_width();
            let label = label.as_deref().map(words).unwrap_or_default();
            let response = if *beside {
                kit::field_row(ui, width, &label, |ui, width| field(ui, width))
            } else {
                if !label.is_empty() {
                    ui.label(kit::muted(label));
                }
                field(ui, width)
            };
            if wants {
                response.request_focus();
                values.focus = None;
            }
            if response.changed() {
                values.say(value, text);
            }
            let entered = response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            match enter {
                Some(enter) if entered => code(enter),
                _ if response.changed() => code(value),
                _ => None,
            }
        }
        Kind::Buttons { items } => ui.horizontal_wrapped(|ui| buttons(ui, items, values)).inner,
        Kind::Answers { items } => kit::answer_row(ui, |ui| buttons(ui, items, values)),
        Kind::Choice { value, items } => {
            let chosen = ui.horizontal_wrapped(|ui| items.iter().filter(|item| kit::button(ui, &words(&item.text), true, values.text(value) == item.code).clicked()).last()).inner;
            choose(values, value, chosen)
        }
        Kind::Tabs { value, items } => {
            let chosen = ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = qnc_style::size("space.group");
                items.iter().filter(|item| kit::tab(ui, &words(&item.text), values.text(value) == item.code).clicked()).last()
            });
            choose(values, value, chosen.inner)
        }
        Kind::Switch { value, items } => {
            let labels = [words(&items[0].text), words(&items[1].text)];
            let selected = usize::from(values.text(value) == items[1].code);
            let changed = kit::show_two_way_switch(ui, [&labels[0], &labels[1]], selected, Default::default());
            choose(values, value, changed.map(|at| &items[at]))
        }
        Kind::Menu { value, label, items } => {
            let shown = items.iter().find(|item| item.code == values.text(value)).map(|item| words(&item.text)).unwrap_or_default();
            let all = || items.iter().map(|item| (item.code == values.text(value), words(&item.text)));
            let picked = kit::field_row(ui, ui.available_width(), &label.as_deref().map(words).unwrap_or_default(), |ui, width| kit::menu(ui, board.field(value), width, shown, all()).1);
            choose(values, value, picked.map(|at| &items[at]))
        }
        Kind::Check { value, text } => {
            let mut on = values.is_on(value);
            let changed = kit::check_box(ui, &mut on, words(text), true).changed();
            values.turn(value, on);
            changed.then(|| code(value)).flatten()
        }
        Kind::List { value, entries, height } => {
            let height = height.as_deref().map_or(f32::INFINITY, qnc_style::size);
            let mut pressed = None;
            egui::ScrollArea::vertical().max_height(height).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for entry in values.entries(entries) {
                    let line = entry.lines.first().map(|(tone, line)| toned(*tone, line.clone())).unwrap_or_default();
                    if kit::list_row(ui, values.text(value) == entry.code, line).clicked() {
                        pressed = Some(entry.code.clone());
                    }
                }
            });
            let pressed = pressed?;
            values.say(value, pressed.clone());
            Some(Said { code: value.clone(), entry: Some(pressed) })
        }
        Kind::Records { entries } => {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                for entry in values.entries(entries) {
                    for (tone, line) in &entry.lines {
                        ui.label(toned(*tone, line.clone()));
                    }
                    kit::rule(ui);
                }
            });
            None
        }
        Kind::Progress { value, label } => {
            let share = values.share(value);
            kit::field_row(ui, ui.available_width(), &label.as_deref().map(words).unwrap_or_default(), |ui, _| kit::progress(ui, share));
            None
        }
        Kind::Works { entries, code, hint } => {
            let mut said = None;
            for entry in values.entries(entries) {
                let name = entry.lines.first().map(|(_, line)| line.as_str()).unwrap_or_default();
                let hint = entry.stops.then(|| words(hint));
                if kit::progress_row(ui, ui.id().with(&entry.code), name, entry.share, &entry.count, entry.stopped, hint.as_deref()) {
                    said = Some(Said { code: code.clone(), entry: Some(entry.code.clone()) });
                }
            }
            said
        }
        Kind::Panel { rows } => framed(kit::panel_frame(), board, ui, rows, values, places),
        Kind::Card { on, rows } => framed(kit::card_frame(on.as_ref().is_some_and(|on| values.is_on(on))), board, ui, rows, values, places),
        Kind::Window { title, rows } => kit::dialog_frame()
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                kit::window_title(ui, title, &words(title), kit::Icon::Close);
                ui.add_space(qnc_style::size("space.normal"));
                self::rows(board, ui, rows, values, places)
            })
            .inner,
        Kind::Navigation { value, items } => {
            let height = qnc_style::size("navigation.row_height");
            let (bar, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height), egui::Sense::hover());
            let (mut left, mut chosen) = (bar.left(), None);
            for item in items {
                let label = words(&item.text);
                let place = egui::Rect::from_min_size(egui::pos2(left, bar.top()), egui::vec2(kit::nav_item_width(ui.ctx(), &label), height));
                left = place.right();
                if kit::nav_item(ui, place, ui.id().with(&item.code), &label, values.text(value) == item.code, kit::Mark::Under) {
                    chosen = Some(item);
                }
            }
            choose(values, value, chosen)
        }
        Kind::Chip { value, text } => {
            let (bar, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), qnc_style::size("title_bar.height")), egui::Sense::hover());
            kit::chip(ui, bar, ui.id().with(value), &words(text), values.share(value));
            None
        }
        Kind::Place { name } => places(name, ui),
        Kind::Bar { cells } => bar(board, ui, cells, values, places),
        Kind::Columns { columns } => ui.columns(columns.len(), |parts| {
            let mut said = None;
            for (at, (ui, rows)) in parts.iter_mut().zip(columns).enumerate() {
                let this = ui.push_id(("column", at), |ui| self::rows(board, ui, rows, values, places)).inner;
                said = said.take().or(this);
            }
            said
        }),
        // The clips, the tracks, the transcript and the rest that shows things of the caller.
        _ => crate::media::draw(board, ui, kind, values),
    }
}

/// The cells of a bar. How wide and high one is, is known from its last drawing.
fn bar(board: &Board, ui: &mut Ui, cells: &[Cell], values: &mut Values, places: &mut Places<'_>) -> Answer {
    let id = ui.id();
    let room = kit::part_bar(ui);
    let gap = qnc_style::size("space.normal");
    let was = |ui: &Ui, at: usize| ui.data(|data| data.get_temp::<egui::Vec2>(id.with(at))).unwrap_or_default();
    let sizes: Vec<Option<f32>> = cells
        .iter()
        .enumerate()
        .map(|(at, cell)| match cell.size.as_str() {
            "rest" => None,
            "content" => Some(was(ui, at).x),
            name => Some(qnc_style::size(name)),
        })
        .collect();
    // An empty cell takes no space of its own.
    let after = |size: &Option<f32>| if *size == Some(0.0) { 0.0 } else { gap };
    let used: f32 = sizes.iter().map(|size| size.unwrap_or_default() + after(size)).sum::<f32>() - gap;
    let rest = (room.width() - used).max(0.0) / sizes.iter().filter(|size| size.is_none()).count().max(1) as f32;
    let (mut left, mut said) = (room.left(), None);
    for (at, (cell, size)) in cells.iter().zip(&sizes).enumerate() {
        let wide = size.unwrap_or(rest);
        let seen = was(ui, at);
        // Drawn with all the room, so that what is in it can say its width.
        let right = if cell.size == "content" { room.right().max(left) } else { left + wide };
        let top = room.center().y - seen.y / 2.0;
        let place = egui::Rect::from_min_max(egui::pos2(left, top), egui::pos2(right, top + seen.y.max(room.height())));
        let mut inside = ui.new_child(egui::UiBuilder::new().id_salt(("cell", at)).max_rect(place));
        // Words in a bar stand in one line.
        inside.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        said = said.or(rows(board, &mut inside, &cell.rows, values, places));
        let drawn = inside.min_rect().size().ceil();
        if drawn != seen {
            ui.data_mut(|data| data.insert_temp(id.with(at), drawn));
            ui.ctx().request_repaint();
        }
        left += wide + after(size);
    }
    said
}

fn framed(frame: egui::Frame, board: &Board, ui: &mut Ui, rows: &[Row], values: &mut Values, places: &mut Places<'_>) -> Answer {
    frame
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            self::rows(board, ui, rows, values, places)
        })
        .inner
}

fn choose(values: &mut Values, value: &str, chosen: Option<&Choice>) -> Answer {
    let chosen = chosen?;
    values.say(value, chosen.code.clone());
    Some(Said { code: value.into(), entry: Some(chosen.code.clone()) })
}

fn buttons(ui: &mut Ui, items: &[Button], values: &Values) -> Answer {
    let mut said = None;
    for item in items {
        if item.when.as_ref().is_some_and(|when| !values.is_on(when)) {
            continue;
        }
        let on = item.on.as_ref().is_some_and(|on| values.is_on(on));
        let works = item.works.as_ref().is_none_or(|works| values.is_on(works));
        let text = words(&item.text);
        let response = match item.kind {
            ButtonKind::Main => kit::main_button(ui, &text, works),
            ButtonKind::Plain => kit::button(ui, &text, works, on),
            ButtonKind::Small => kit::small_button(ui, &text, works, on),
            ButtonKind::Danger => kit::danger_button(ui, &text, works, on),
            ButtonKind::Filled => kit::filled_button(ui, &text, works),
        };
        if response.clicked() {
            said = code(&item.code);
        }
    }
    said
}
