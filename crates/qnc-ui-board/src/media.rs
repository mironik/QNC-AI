//! The kinds that show things of the caller: clips, pictures, tracks, what was said, blocks, tables.

use super::draw::{code, toned, Answer};
use super::*;
use qnc_ui_kit as kit;

/// The name of the colour of a tone in the style.
fn ink(tone: Tone) -> &'static str {
    match tone {
        Tone::Error => "danger",
        Tone::Done => "done",
        Tone::Muted | Tone::Small => "muted",
        _ => "text",
    }
}

fn line(entry: &Entry, at: usize) -> &str {
    entry.lines.get(at).map_or("", |(_, line)| line)
}

fn beside<T>(ui: &mut Ui, label: &Option<String>, field: impl FnOnce(&mut Ui, f32) -> T) -> T {
    kit::field_row(ui, ui.available_width(), &label.as_deref().map(words).unwrap_or_default(), field)
}

fn pressed(values: &mut Values, value: &str, entry: Option<String>) -> Answer {
    let entry = entry?;
    values.say(value, entry.clone());
    Some(Said { code: value.into(), entry: Some(entry) })
}

pub(super) fn draw(board: &Board, ui: &mut Ui, kind: &Kind, values: &mut Values) -> Answer {
    match kind {
        Kind::Clips { value, entries, tick } => {
            let mut said = None;
            let width = kit::clip_width(ui);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(qnc_style::size("media_card.gap"), qnc_style::size("space.group"));
                for entry in values.entries(entries) {
                    let clip = kit::Clip {
                        name: line(entry, 0),
                        time: line(entry, 1),
                        picture: entry.picture,
                        dots: &entry.dots,
                        chosen: values.text(value) == entry.code,
                        tick: tick.as_ref().map(|_| entry.on),
                        off: entry.off,
                    };
                    if let Some(press) = kit::clip_card(ui, board.field(entries).with(&entry.code), &clip, width) {
                        said = Some((press, entry.code.clone()));
                    }
                }
            });
            match (said?, tick) {
                ((kit::ClipPress::Tick, entry), Some(tick)) => Some(Said { code: tick.clone(), entry: Some(entry) }),
                ((_, entry), _) => pressed(values, value, Some(entry)),
            }
        }
        Kind::Picture { value, over, hint, code: says, taken, lit } => {
            let shown = match values.get(value) {
                Some(Value::Picture(shown)) => Some(*shown),
                _ => None,
            };
            let over = over.as_deref().map_or("", |over| values.text(over));
            let on = |name: &Option<String>, none: bool| name.as_ref().map_or(none, |name| values.is_on(name));
            kit::picture(ui, shown, &words(hint), over, on(taken, false), !on(lit, true)).clicked().then(|| code(says)).flatten()
        }
        Kind::Axis { value, tracks, marks, within } => {
            let names: Vec<String> = tracks.iter().map(|track| words(&track.label)).collect();
            let shown: Vec<_> = tracks.iter().zip(&names).filter_map(|(track, name)| Some((name.as_str(), of(track, values)?))).collect();
            let marks_of = match marks.as_ref().and_then(|marks| values.get(marks)) {
                Some(Value::Marks(marks)) => marks.as_slice(),
                _ => &[],
            };
            let within = match within.as_ref().and_then(|within| values.get(within)) {
                Some(Value::Within(from, to)) => Some((*from, *to)),
                _ => None,
            };
            let playhead = values.is_on(value).then(|| values.share(value));
            match kit::axis(ui, board.field(value), &shown, marks_of, within, playhead)? {
                kit::AxisPress::At(share) => {
                    values.set(value, Value::Share(share));
                    code(value)
                }
                kit::AxisPress::Mark(entry) => Some(Said { code: marks.clone()?, entry: Some(entry) }),
                kit::AxisPress::Part(track, entry) => {
                    let track = tracks.iter().filter(|track| of(track, values).is_some()).nth(track)?;
                    Some(Said { code: track.value.clone(), entry: Some(entry) })
                }
            }
        }
        Kind::Meters { sounds } => {
            let names: Vec<String> = sounds.iter().map(|sound| words(&sound.label)).collect();
            let sounds: Vec<(&str, f32)> = sounds.iter().zip(&names).map(|(sound, name)| (name.as_str(), values.share(&sound.value))).collect();
            kit::meters(ui, &sounds);
            None
        }
        Kind::Speech { value, sentences } => {
            let sentences_of = match values.get(sentences) {
                Some(Value::Sentences(sentences)) => sentences.as_slice(),
                _ => &[],
            };
            let word = kit::speech(ui, board.field(value), sentences_of, values.text(value));
            pressed(values, value, word)
        }
        Kind::Blocks { value, entries } => {
            let mut said = None;
            for entry in values.entries(entries) {
                let Some(((_, text), before)) = entry.lines.split_last() else { continue };
                let before: Vec<String> = before.iter().map(|(_, line)| line.clone()).collect();
                if kit::text_block(ui, board.field(entries).with(&entry.code), &before, text, values.text(value) == entry.code).clicked() {
                    said = Some(entry.code.clone());
                }
            }
            pressed(values, value, said)
        }
        Kind::Message { text, value, tone } => {
            let said = text.as_deref().map(words).or(value.as_deref().map(|value| values.text(value).to_string())).unwrap_or_default();
            if !said.is_empty() {
                kit::message(ui, toned(*tone, said), ink(*tone));
            }
            None
        }
        Kind::Tags { value, entries } => {
            let mut said = None;
            ui.horizontal_wrapped(|ui| {
                for entry in values.entries(entries) {
                    let tone = entry.lines.first().map_or(Tone::Plain, |(tone, _)| *tone);
                    if kit::tag(ui, line(entry, 0), &entry.count, ink(tone), entry.on || values.text(value) == entry.code).clicked() {
                        said = Some(entry.code.clone());
                    }
                }
            });
            pressed(values, value, said)
        }
        Kind::Timecode { value, label, tone } => {
            kit::timecode(ui, &label.as_deref().map(words).unwrap_or_default(), values.text(value), ink(*tone));
            None
        }
        Kind::Key { value } => {
            kit::key(ui, values.text(value));
            None
        }
        Kind::Stepper { value, label } => {
            let step = beside(ui, label, |ui, _| kit::stepper(ui, values.text(value)))?;
            Some(Said { code: value.clone(), entry: Some(step.to_string()) })
        }
        Kind::Slider { value, label } => {
            let mut share = values.share(value);
            let changed = beside(ui, label, |ui, _| kit::slider(ui, &mut share).changed());
            values.set(value, Value::Share(share));
            changed.then(|| code(value)).flatten()
        }
        Kind::Table { value, heads, entries } => {
            let mut said = None;
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                kit::table_head(ui, &heads.iter().map(|head| words(&head.text)).collect::<Vec<_>>());
                for entry in values.entries(entries) {
                    let cells: Vec<String> = (0..heads.len()).map(|at| line(entry, at).to_string()).collect();
                    if kit::table_row(ui, &cells, values.text(value) == entry.code).clicked() {
                        said = Some(entry.code.clone());
                    }
                }
            });
            pressed(values, value, said)
        }
        Kind::Tree { value, entries, turns } => {
            let (mut said, mut turned) = (None, None);
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for entry in values.entries(entries) {
                    let (row, sign) = kit::tree_row(ui, board.field(entries).with(&entry.code), entry.depth, entry.open, line(entry, 0), values.text(value) == entry.code);
                    if sign {
                        turned = Some(entry.code.clone());
                    } else if row.clicked() {
                        said = Some(entry.code.clone());
                    }
                }
            });
            match turned {
                Some(entry) => Some(Said { code: turns.clone(), entry: Some(entry) }),
                None => pressed(values, value, said),
            }
        }
        Kind::Names { entries, value, removes, adds, hint } => {
            let mut said = None;
            let button = qnc_style::size("controls.chrome_control_height");
            for entry in values.entries(entries) {
                ui.horizontal(|ui| {
                    let room = ui.available_width() - button - ui.spacing().item_spacing.x;
                    ui.allocate_ui_with_layout(egui::vec2(room, button), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.set_width(room);
                        ui.label(kit::plain(line(entry, 0)));
                    });
                    if kit::sign_button(ui, board.field(entries).with(&entry.code), kit::Icon::Close, false).clicked() {
                        said = Some(Said { code: removes.clone(), entry: Some(entry.code.clone()) });
                    }
                });
            }
            let mut text = values.text(value).to_string();
            let width = ui.available_width();
            let field = ui.add(kit::row_field(&mut text, width).id(board.field(value)).hint_text(kit::muted(words(hint))));
            if field.changed() {
                values.say(value, text);
            }
            let entered = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            said.or(entered.then(|| code(adds)).flatten())
        }
        Kind::Signs { items } => {
            let mut said = None;
            ui.horizontal(|ui| {
                for item in items {
                    let icon = kit::Icon::named(&item.icon).unwrap_or_else(|| panic!("board {}: no sign '{}'", board.board, item.icon));
                    let on = item.on.as_ref().is_some_and(|on| values.is_on(on));
                    let press = kit::sign_button(ui, board.field(&item.code), icon, on);
                    let press = match &item.hint {
                        Some(hint) => press.on_hover_text(words(hint)),
                        None => press,
                    };
                    if press.clicked() {
                        said = code(&item.code);
                    }
                }
            });
            said
        }
        _ => unreachable!("drawn with the plain kinds"),
    }
}

/// What a track shows, when the caller has it.
fn of<'a>(track: &TrackRow, values: &'a Values) -> Option<kit::Track<'a>> {
    Some(match (track.shows, values.get(&track.value)?) {
        (Shows::Pictures, Value::Pictures(pictures)) => {
            let used = match track.used.as_ref().and_then(|used| values.get(used)) {
                Some(Value::Parts(parts)) => parts.as_slice(),
                _ => &[],
            };
            kit::Track::Pictures(pictures, used)
        }
        (Shows::Sound, Value::Sound(peaks)) => {
            let level = match track.level.as_ref().and_then(|level| values.get(level)) {
                Some(Value::Line(points)) => points.as_slice(),
                _ => &[],
            };
            kit::Track::Sound(peaks, level)
        }
        (Shows::Parts, Value::Parts(parts)) => kit::Track::Parts(parts),
        (Shows::Words, Value::Parts(parts)) => kit::Track::Words(parts),
        _ => return None,
    })
}
