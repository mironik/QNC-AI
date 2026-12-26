//! The script as the journalist reads it (user 2026-11-30, MA Script): a block is a row, its
//! mark, time and, of a statement, timecode, clip and caption on the left, its text on the
//! right, its notes and the shots it wants in a space that opens under the text; the statements
//! made in AI Media Assist that wait are cards beside the story. It paints the script view with
//! the app's theme and gives catalog actions.

use eframe::egui::{self, Align, Layout, Rect, RichText, Sense, Ui, UiBuilder};
use qnc_action_event::ActionEvent;
use qnc_script::{BlockRow, Role, ScriptView, WaitingStatement, ADD_STATEMENT, PANEL, SELECT};

/// The width of the mark and time in front of a block's text on the clean form.
fn style_mark_width() -> f32 {
    qnc_style::size("script.mark_width")
}
/// The width of the covers beside an OFF's text.
fn style_covers_width() -> f32 {
    qnc_style::size("script.covers_width")
}

/// A block as a row of the story on the clean form (user 2026-11-30, MA Script: "premium", the
/// logic of the form, not its technique): on the left its mark and time, and of a statement its
/// timecode from-to, the name of its clip and its caption (user 2026-11-30: "sve na lijevoj
/// strani"); on the right its text. What goes to the editor and the proofreader beside the text
/// (the shots wanted, the notes) is a space under the text that opens and closes (`notes_drop`);
/// its shots are numbered through the story from `shot_from`. Right of an OFF's text are its
/// covers, suggested or accepted (user 2026-11-30: "u desnoj strani mogu biti prijedlozi ili
/// kategorije pokrivalica"), only where there are some. Nothing is boxed
/// but the chosen block, which also shows its buttons (open, up, down, remove).
pub fn line(ui: &mut Ui, place: &'static str, block: &BlockRow, view: &ScriptView, theme: &qnc_desktop_theme::Theme, style: qnc_ui_kit::ChromeButtonStyle, shot_from: usize) -> Option<ActionEvent> {
    let chosen = view.selected == Some(block.block.id);
    let parts = crate::block_parts(block);
    let several = parts.len() > 1;
    let width = ui.available_width();
    let top = ui.cursor().min;
    let background = ui.painter().add(egui::Shape::Noop);
    let pad = 8.0;
    let mut asked = None;
    let mut picked = false;
    let left = Rect::from_min_max(egui::pos2(top.x + pad, top.y + pad), egui::pos2(top.x + style_mark_width(), top.y + 100_000.0));
    let mut mark = ui.new_child(UiBuilder::new().max_rect(left).layout(Layout::top_down(Align::Min)));
    mark.set_width(left.width());
    picked |= mark.add(egui::Label::new(RichText::new(&block.mark).color(crate::mark_colour(block, theme)).strong().size(theme.font_ui + 1.0)).sense(Sense::click())).clicked();
    mark.label(RichText::new(qnc_script::seconds_label(block.seconds)).color(theme.text_muted).size(theme.font_ui));
    if block.is_clip() {
        let small = |text: String| RichText::new(text).color(theme.text_muted).size(theme.font_ui - 1.0);
        // Its timecode from-to and its length (user 2026-11-30: on the left, of every statement):
        // of a statement of one range its own, of a composite one a line for each part.
        if several {
            for (index, piece) in block.block.pieces.iter().enumerate() {
                mark.add(egui::Label::new(small(format!("{}. {} - {}  {}", index + 1, piece.start_tc, piece.end_tc, piece.length))).truncate());
            }
        } else if !block.block.start_tc.is_empty() {
            mark.add(egui::Label::new(small(format!("{} - {}  {}", block.block.start_tc, block.block.end_tc, block.block.length))).truncate());
        }
        if !block.block.clip_name.is_empty() {
            mark.add(egui::Label::new(small(block.block.clip_name.clone())).truncate());
        }
        let (caption, colour) = crate::caption_text(block, theme);
        mark.add(egui::Label::new(RichText::new(caption).color(colour).size(theme.font_ui)).wrap());
    }
    // The covers of an OFF beside its text, where it has some and the row is wide enough.
    let id = block.block.id;
    let covered = block.role == Some(Role::Spoken) && (!block.block.covers.is_empty() || view.proposal.as_ref().is_some_and(|proposal| proposal.iter().any(|(block, covers)| *block == id && !covers.is_empty())));
    let side = if covered && width > style_mark_width() + style_covers_width() + 320.0 { style_covers_width() } else { 0.0 };
    let right = Rect::from_min_max(egui::pos2(top.x + style_mark_width() + pad, top.y + pad), egui::pos2(top.x + width - side - pad, top.y + 100_000.0));
    let mut text = ui.new_child(UiBuilder::new().max_rect(right).layout(Layout::top_down(Align::Min)));
    text.set_width(right.width());
    for (index, (_, said)) in parts.iter().enumerate() {
        if several {
            if index > 0 {
                text.add_space(qnc_style::size("space.tight"));
                // The join before the part, while the statement is open as a SubSegment.
                let open = view.subsegment.as_ref().filter(|open| open.block_id == block.block.id).and_then(|open| Some((open, open.parts.get(index)?)));
                if let Some((open, part)) = open {
                    if let Some(event) = crate::part_controls::join_cell(&mut text, open, index, part, theme, view.ai.allows(qnc_script::JOIN_SMOOTH)) {
                        asked = Some(event);
                    }
                }
            }
            text.label(RichText::new(format!("{}.", index + 1)).color(theme.text_muted).size(theme.font_ui - 1.0));
        }
        let (event, clicked) = crate::part_text(&mut text, place, block, view, theme, index, said);
        if event.is_some() {
            asked = event;
        }
        picked |= clicked;
    }
    let notes_top = text.min_rect().bottom();
    if let Some(event) = notes_drop(&mut text, block, view, theme, shot_from) {
        asked = Some(event);
    }
    if chosen {
        text.add_space(qnc_style::size("space.tight"));
        text.horizontal(|ui| {
            if let Some(event) = crate::block_buttons(ui, block, view, theme, style, true) {
                asked = Some(event);
            }
        });
    }
    let mut bottom = mark.min_rect().bottom().max(text.min_rect().bottom());
    if covered {
        let mut covers = block.clone();
        covers.block.broll_note.clear();
        if side > 0.0 {
            let at = Rect::from_min_max(egui::pos2(top.x + width - side, top.y + pad), egui::pos2(top.x + width - pad, top.y + 100_000.0));
            let mut beside = ui.new_child(UiBuilder::new().max_rect(at).layout(Layout::top_down(Align::Min)));
            beside.set_width(at.width());
            crate::paint_covers(&mut beside, &covers, view, theme);
            bottom = bottom.max(beside.min_rect().bottom());
        } else {
            crate::paint_covers(&mut text, &covers, view, theme);
            bottom = bottom.max(text.min_rect().bottom());
        }
    }
    let bottom = bottom + pad;
    let rect = Rect::from_min_max(top, egui::pos2(top.x + width, bottom));
    if chosen {
        ui.painter().set(background, egui::Shape::rect_filled(rect, 6.0, theme.surface));
        ui.painter().rect_stroke(rect, 6.0, egui::Stroke::new(qnc_style::size("line.thin"), theme.focus), egui::StrokeKind::Inside);
    }
    // The row itself chooses the block where nothing else took the click. It is not a widget of
    // its own over the row: one laid over the buttons of the block took their clicks (live
    // 2026-11-30: up, down and remove did nothing).
    // A click in the space of its notes (a field written in, the line that opens it) or on its
    // buttons is theirs.
    let own = Rect::from_min_max(egui::pos2(right.left(), notes_top), egui::pos2(right.right(), bottom));
    picked |= ui.rect_contains_pointer(rect) && !ui.rect_contains_pointer(own) && ui.input(|input| input.pointer.primary_clicked());
    ui.allocate_rect(rect, Sense::hover());
    if asked.is_none() && picked {
        return Some(ActionEvent::key(SELECT).with_target(block.block.id.to_string()).at(PANEL));
    }
    asked
}

/// What goes with a block to the editor and the proofreader, hidden under its text (user
/// 2026-11-30: the journalist's form has no right side; "sakriveni dropdown prostor ispod offa i
/// izjava, pa se moze otvoriti za popuniti ili procitati"): a small line that opens it, marked
/// when something is written there; open, the shots wanted for B-roll under an OFF and the fields
/// the block's kind places right (shots, notes). Whether it is open is a view choice of this
/// process (egui memory).
fn notes_drop(ui: &mut Ui, block: &BlockRow, view: &ScriptView, theme: &qnc_desktop_theme::Theme, shot_from: usize) -> Option<ActionEvent> {
    let kind = view.profile.as_ref().and_then(|profile| profile.kind(&block.block.kind))?;
    let spoken = block.role == Some(Role::Spoken);
    if !spoken && kind.right.is_empty() {
        return None;
    }
    let id = block.block.id;
    let written = !block.block.broll_note.trim().is_empty() || kind.right.iter().any(|path| !view.field_value(id, path).trim().is_empty());
    let key = egui::Id::new(("qnc_script_notes_open", id));
    let mut open = ui.ctx().data(|data| data.get_temp::<bool>(key)).unwrap_or(false);
    let arrow = if open { "▾" } else { "▸" };
    let colour = if written { theme.focus } else { theme.text_muted };
    let label = egui::Label::new(RichText::new(format!("{arrow} {}", qnc_ui_text::text("writer.notes_drop"))).color(colour).size(theme.font_ui - 1.0)).sense(Sense::click());
    if ui.add(label).clicked() {
        open = !open;
        ui.ctx().data_mut(|data| data.insert_temp(key, open));
    }
    if !open {
        return None;
    }
    let mut asked = None;
    if spoken {
        ui.label(RichText::new(qnc_ui_text::text("writer.broll_note")).color(theme.text_muted).size(theme.font_ui));
        let mut note = view.field_value(id, qnc_script::BROLL_NOTE);
        let edit = ui.add(qnc_ui_kit::text_field(&mut note).hint_text(qnc_ui_text::text("writer.broll_note_hint")).desired_width(ui.available_width()));
        if edit.changed() {
            asked = Some(ActionEvent::key(qnc_script::FIELD_TEXT).with_target(qnc_script::FieldEdit::target(id, qnc_script::BROLL_NOTE, &note)).at(PANEL));
        } else if edit.lost_focus() {
            asked = Some(ActionEvent::key(qnc_script::FIELD_COMMIT).with_target(id.to_string()).at(PANEL));
        }
        // A category of the project's covers (what SigLIP wrote of its shots) goes into the shots
        // wanted beside what the journalist typed, written at once.
        if !view.cover_categories.is_empty() {
            egui::ComboBox::from_id_salt(("qnc_script_cover_category", id)).selected_text(qnc_ui_text::text("writer.cover_category")).show_ui(ui, |ui| {
                for (name, count) in &view.cover_categories {
                    let has = qnc_script::wanted_terms(&note).iter().any(|term| term.eq_ignore_ascii_case(name));
                    if ui.selectable_label(has, format!("{name}  ({count})")).clicked() && !has {
                        let joined = if note.trim().is_empty() { name.clone() } else { format!("{}, {name}", note.trim().trim_end_matches(',')) };
                        asked = Some(ActionEvent::key(qnc_script::FIELD_SET).with_target(qnc_script::FieldEdit::target(id, qnc_script::BROLL_NOTE, &joined)).at(PANEL));
                    }
                }
            });
        }
        ui.add_space(qnc_style::size("space.tight"));
    }
    if let Some(event) = crate::paint_fields(ui, block, view, theme, crate::Place::Right, shot_from) {
        asked = Some(event);
    }
    asked
}

/// The statements made in AI Media Assist that no block uses yet, as a narrow column of cards
/// beside the story (user 2026-11-30): the caption, the time, what is said and "Into the story".
pub fn waiting_cards(ui: &mut Ui, waiting: &[WaitingStatement], theme: &qnc_desktop_theme::Theme, style: qnc_ui_kit::ChromeButtonStyle) -> Option<ActionEvent> {
    let mut asked = None;
    ui.label(RichText::new(qnc_ui_text::fill("writer.waiting_short", &[("n", &waiting.len().to_string())])).color(theme.text_muted).size(theme.font_ui));
    ui.add_space(qnc_style::size("space.tight"));
    for statement in waiting {
        egui::Frame::new().stroke(egui::Stroke::new(qnc_style::size("line.thin"), theme.border)).corner_radius(6.0).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let caption = if statement.caption.is_empty() { statement.clip_name.as_str() } else { statement.caption.as_str() };
            ui.add(egui::Label::new(RichText::new(caption).color(theme.text).size(theme.font_ui)).wrap());
            ui.add(egui::Label::new(RichText::new(&statement.time).color(theme.text_muted).size(theme.font_ui - 1.0)).truncate());
            if statement.parts > 1 {
                ui.label(RichText::new(qnc_ui_text::fill("writer.waiting_parts", &[("n", &statement.parts.to_string())])).color(theme.text_muted).size(theme.font_ui - 1.0));
            }
            if !statement.text.is_empty() {
                let said: String = statement.text.chars().take(90).collect();
                let said = if said.len() < statement.text.len() { format!("{said}…") } else { said };
                ui.add(egui::Label::new(RichText::new(said).color(theme.text_muted).italics().size(theme.font_ui - 1.0)).wrap());
            }
            ui.add_space(qnc_style::size("space.hair"));
            if qnc_ui_kit::chrome_button(ui, qnc_ui_text::text("writer.waiting_add"), true, false, style).on_hover_text(qnc_ui_text::text("writer.waiting_add_hint")).clicked() {
                asked = Some(ActionEvent::key(ADD_STATEMENT).with_target(statement.shot_id.clone()).at(PANEL));
            }
        });
        ui.add_space(qnc_style::size("space.small"));
    }
    asked
}
