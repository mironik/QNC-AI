//! The script as the written form a journalist writes an OFF on (user 2026-11-27, MA Script:
//! "kolone slične pisanom obrascu"): the anchor's text boxed above, then a table of three
//! columns, the mark and time of a block on the left, the text to read in the middle, its notes
//! and the B-roll it wants on the right; under it the statements made in AI Media Assist that
//! wait for the journalist. It paints the script view with the app's theme and gives catalog
//! actions.

use eframe::egui::{self, Align, Layout, Rect, RichText, Sense, Ui, UiBuilder};
use qnc_action_event::ActionEvent;
use qnc_script::{BlockRow, Role, ScriptView, WaitingStatement, ADD_STATEMENT, PANEL, SELECT};

/// The widths of the table's left and right columns (the middle takes the rest).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Columns {
    pub left: f32,
    pub right: f32,
}

impl Columns {
    /// The columns of a table `width` wide: the left a fifth (220 to 300), the right a quarter
    /// (220 to 340).
    pub fn of(width: f32) -> Self {
        Self { left: (width * 0.2).clamp(220.0, 300.0), right: (width * 0.25).clamp(220.0, 340.0) }
    }
}

/// The inner padding of a cell.
const PAD: f32 = 6.0;

/// One row of the table: the three cells painted top down, the row as high as its highest cell,
/// `fill` behind it and the lines of the cells around it.
fn row<A, B, C>(ui: &mut Ui, theme: &qnc_desktop_theme::Theme, columns: Columns, fill: egui::Color32, outline: egui::Stroke, left: impl FnOnce(&mut Ui) -> A, middle: impl FnOnce(&mut Ui) -> B, right: impl FnOnce(&mut Ui) -> C) -> (A, B, C) {
    let width = ui.available_width();
    let top = ui.cursor().min;
    let background = ui.painter().add(egui::Shape::Noop);
    let middle_width = (width - columns.left - columns.right).max(160.0);
    let xs = [top.x, top.x + columns.left, top.x + columns.left + middle_width, top.x + width];
    let mut bottom = top.y + theme.chrome_control_height;
    let cell = |x0: f32, x1: f32, ui: &mut Ui| {
        let rect = Rect::from_min_max(egui::pos2(x0 + PAD, top.y + PAD), egui::pos2(x1 - PAD, top.y + 100_000.0));
        ui.new_child(UiBuilder::new().max_rect(rect).layout(Layout::top_down(Align::Min)))
    };
    let mut first = cell(xs[0], xs[1], ui);
    first.set_width(xs[1] - xs[0] - 2.0 * PAD);
    let a = left(&mut first);
    bottom = bottom.max(first.min_rect().bottom());
    let mut second = cell(xs[1], xs[2], ui);
    second.set_width(xs[2] - xs[1] - 2.0 * PAD);
    let b = middle(&mut second);
    bottom = bottom.max(second.min_rect().bottom());
    let mut third = cell(xs[2], xs[3], ui);
    third.set_width(xs[3] - xs[2] - 2.0 * PAD);
    let c = right(&mut third);
    bottom = bottom.max(third.min_rect().bottom());
    let rect = Rect::from_min_max(top, egui::pos2(xs[3], bottom + PAD));
    ui.painter().set(background, egui::Shape::rect_filled(rect, 0.0, fill));
    let line = egui::Stroke::new(1.0, theme.border);
    for x in [xs[1], xs[2]] {
        ui.painter().line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], line);
    }
    ui.painter().rect_stroke(rect, 0.0, outline, egui::StrokeKind::Inside);
    ui.allocate_rect(rect, Sense::hover());
    (a, b, c)
}

/// The table's head: what each column holds, on the dark of the theme.
pub fn head(ui: &mut Ui, theme: &qnc_desktop_theme::Theme, columns: Columns) {
    let title = |ui: &mut Ui, key: &'static str| {
        ui.label(RichText::new(qnc_ui_text::text(key)).color(theme.text_muted).strong().size(theme.font_ui - 1.0));
    };
    row(ui, theme, columns, theme.surface_alt, egui::Stroke::new(1.0, theme.border), |ui| title(ui, "writer.col_mark"), |ui| title(ui, "writer.col_text"), |ui| title(ui, "writer.col_notes"));
}

/// A block as a row of the table: on the left its mark, time, the caption of a statement, the
/// record of a recorded text and its buttons; in the middle its text (each part of a composite
/// statement with its timecodes and the join before it); on the right what the journalist wants
/// for B-roll and the covers suggested or accepted.
pub fn block(ui: &mut Ui, place: &'static str, block: &BlockRow, view: &ScriptView, theme: &qnc_desktop_theme::Theme, style: qnc_ui_kit::ChromeButtonStyle, columns: Columns) -> Option<ActionEvent> {
    let chosen = view.selected == Some(block.block.id);
    let outline = if chosen { egui::Stroke::new(1.5, theme.focus) } else { egui::Stroke::new(1.0, theme.border) };
    let fill = if block.is_clip() { theme.surface } else { theme.bg };
    let parts = crate::block_parts(block);
    let several = parts.len() > 1;
    let ((left_asked, left_picked), (middle_asked, middle_picked), right_asked) = row(
        ui,
        theme,
        columns,
        fill,
        outline,
        |ui| {
            let mut asked = None;
            let picked = ui.add(egui::Label::new(RichText::new(&block.mark).color(crate::mark_colour(block, theme)).strong().size(theme.font_ui + 2.0)).sense(Sense::click())).clicked();
            let time = if several { crate::parts_detail(block) } else { parts.first().map(|(time, _)| time.clone()).unwrap_or_default() };
            if !time.is_empty() {
                ui.label(RichText::new(time).color(theme.text_muted).size(theme.font_ui));
            }
            if block.is_clip() {
                let (caption, colour) = crate::caption_text(block, theme);
                ui.add(egui::Label::new(RichText::new(caption).color(colour).size(theme.font_ui)).wrap());
            }
            if let Some(event) = crate::voice_row(ui, block, view, theme, style) {
                asked = Some(event);
            }
            crate::recording_bar(ui, block, view, theme);
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                if let Some(event) = crate::block_buttons(ui, block, view, theme, style, true) {
                    asked = Some(event);
                }
            });
            (asked, picked)
        },
        |ui| {
            let mut asked = None;
            let mut picked = false;
            for (index, (time, text)) in parts.iter().enumerate() {
                if several {
                    if index > 0 {
                        ui.separator();
                        // The join before the part, while the statement is open as a SubSegment.
                        let open = view.subsegment.as_ref().filter(|open| open.block_id == block.block.id).and_then(|open| Some((open, open.parts.get(index)?)));
                        if let Some((open, part)) = open {
                            if let Some(event) = crate::part_controls::join_cell(ui, open, index, part, theme, view.ai.allows(qnc_script::JOIN_SMOOTH)) {
                                asked = Some(event);
                            }
                        }
                    }
                    ui.label(RichText::new(time).color(theme.text_muted).size(theme.font_ui - 1.0));
                }
                let (event, clicked) = crate::part_text(ui, place, block, view, theme, index, text);
                if event.is_some() {
                    asked = event;
                }
                picked |= clicked;
            }
            (asked, picked)
        },
        |ui| notes(ui, block, view, theme),
    );
    let asked = right_asked.or(middle_asked).or(left_asked);
    // The mark and the text choose the block.
    if asked.is_none() && (left_picked || middle_picked) {
        return Some(ActionEvent::key(SELECT).with_target(block.block.id.to_string()).at(PANEL));
    }
    asked
}

/// The right column of a block: the shots the journalist wants under an OFF and the covers
/// suggested or accepted; nothing for another kind.
fn notes(ui: &mut Ui, block: &BlockRow, view: &ScriptView, theme: &qnc_desktop_theme::Theme) -> Option<ActionEvent> {
    if block.role == Some(Role::Spoken) {
        crate::paint_covers(ui, block, view, theme);
    }
    None
}

/// The anchor's text (NAJAVA, ODJAVA) boxed across the width, above or under the table: its mark
/// and reading time on top with its buttons, its text under them.
pub fn anchor(ui: &mut Ui, place: &'static str, block: &BlockRow, view: &ScriptView, theme: &qnc_desktop_theme::Theme, style: qnc_ui_kit::ChromeButtonStyle) -> Option<ActionEvent> {
    let chosen = view.selected == Some(block.block.id);
    let stroke = if chosen { egui::Stroke::new(1.5, theme.focus) } else { egui::Stroke::new(1.0, theme.border) };
    let mut asked = None;
    let mut picked = false;
    egui::Frame::new().fill(theme.surface).stroke(stroke).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let title = qnc_ui_text::fill("writer.anchor_box", &[("mark", &block.mark)]);
            picked |= ui.add(egui::Label::new(RichText::new(title).color(theme.text).strong().size(theme.font_ui + 1.0)).sense(Sense::click())).clicked();
            ui.label(RichText::new(qnc_script::seconds_label(block.seconds)).color(theme.text_muted).size(theme.font_ui));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if let Some(event) = crate::block_buttons(ui, block, view, theme, style, false) {
                    asked = Some(event);
                }
            });
        });
        ui.add_space(4.0);
        let (event, clicked) = crate::part_text(ui, place, block, view, theme, 0, &block.block.text);
        if event.is_some() {
            asked = event;
        }
        picked |= clicked;
    });
    if asked.is_none() && picked {
        return Some(ActionEvent::key(SELECT).with_target(block.block.id.to_string()).at(PANEL));
    }
    asked
}

/// The statements made in AI Media Assist that no block uses yet, under the table (user
/// 2026-11-27: they wait for the journalist in the script): a title, then a row each, its time,
/// caption and "Into the story" on the left, what is said in it in the middle, its clip on the
/// right.
pub fn waiting(ui: &mut Ui, waiting: &[WaitingStatement], theme: &qnc_desktop_theme::Theme, style: qnc_ui_kit::ChromeButtonStyle, columns: Columns) -> Option<ActionEvent> {
    if waiting.is_empty() {
        return None;
    }
    ui.add_space(10.0);
    ui.label(RichText::new(qnc_ui_text::fill("writer.waiting_title", &[("n", &waiting.len().to_string())])).color(theme.focus).strong().size(theme.font_ui + 1.0));
    ui.add_space(4.0);
    let mut asked = None;
    for statement in waiting {
        let dashed = egui::Stroke::new(1.0, theme.border);
        let (pressed, (), ()) = row(
            ui,
            theme,
            columns,
            theme.bg,
            dashed,
            |ui| {
                ui.label(RichText::new(&statement.time).color(theme.text_muted).size(theme.font_ui));
                if !statement.caption.is_empty() {
                    ui.add(egui::Label::new(RichText::new(&statement.caption).color(theme.text).size(theme.font_ui)).wrap());
                }
                ui.add_space(2.0);
                qnc_ui_kit::chrome_button(ui, qnc_ui_text::text("writer.waiting_add"), true, false, style).on_hover_text(qnc_ui_text::text("writer.waiting_add_hint")).clicked()
            },
            |ui| {
                let (shown, colour) = if statement.text.is_empty() { (qnc_ui_text::text("script.no_words").to_string(), theme.text_muted) } else { (statement.text.clone(), theme.text_muted) };
                ui.add(egui::Label::new(RichText::new(shown).color(colour).italics().size(theme.font_ui + 1.0)).wrap());
            },
            |ui| {
                ui.add(egui::Label::new(RichText::new(&statement.clip_name).color(theme.text_muted).size(theme.font_ui)).truncate());
                if statement.parts > 1 {
                    ui.label(RichText::new(qnc_ui_text::fill("writer.waiting_parts", &[("n", &statement.parts.to_string())])).color(theme.text_muted).size(theme.font_ui));
                }
            },
        );
        if pressed {
            asked = Some(ActionEvent::key(ADD_STATEMENT).with_target(statement.shot_id.clone()).at(PANEL));
        }
    }
    asked
}

/// The width of the mark and time in front of a block's text on the clean form.
const MARK_WIDTH: f32 = 230.0;
/// The width of the covers beside an OFF's text.
const COVERS_WIDTH: f32 = 280.0;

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
    let left = Rect::from_min_max(egui::pos2(top.x + pad, top.y + pad), egui::pos2(top.x + MARK_WIDTH, top.y + 100_000.0));
    let mut mark = ui.new_child(UiBuilder::new().max_rect(left).layout(Layout::top_down(Align::Min)));
    mark.set_width(left.width());
    picked |= mark.add(egui::Label::new(RichText::new(&block.mark).color(crate::mark_colour(block, theme)).strong().size(theme.font_ui + 1.0)).sense(Sense::click())).clicked();
    mark.label(RichText::new(qnc_script::seconds_label(block.seconds)).color(theme.text_muted).size(theme.font_ui));
    if block.is_clip() {
        let small = |text: String| RichText::new(text).color(theme.text_muted).size(theme.font_ui - 1.0);
        // A statement of one range: its timecode from-to (each part of a composite one has its
        // own above its text).
        if !several && !block.block.start_tc.is_empty() {
            mark.add(egui::Label::new(small(format!("{} - {}", block.block.start_tc, block.block.end_tc))).truncate());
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
    let side = if covered && width > MARK_WIDTH + COVERS_WIDTH + 320.0 { COVERS_WIDTH } else { 0.0 };
    let right = Rect::from_min_max(egui::pos2(top.x + MARK_WIDTH + pad, top.y + pad), egui::pos2(top.x + width - side - pad, top.y + 100_000.0));
    let mut text = ui.new_child(UiBuilder::new().max_rect(right).layout(Layout::top_down(Align::Min)));
    text.set_width(right.width());
    for (index, (time, said)) in parts.iter().enumerate() {
        if several {
            if index > 0 {
                text.add_space(4.0);
                // The join before the part, while the statement is open as a SubSegment.
                let open = view.subsegment.as_ref().filter(|open| open.block_id == block.block.id).and_then(|open| Some((open, open.parts.get(index)?)));
                if let Some((open, part)) = open {
                    if let Some(event) = crate::part_controls::join_cell(&mut text, open, index, part, theme, view.ai.allows(qnc_script::JOIN_SMOOTH)) {
                        asked = Some(event);
                    }
                }
            }
            text.label(RichText::new(time).color(theme.text_muted).size(theme.font_ui - 1.0));
        }
        let (event, clicked) = crate::part_text(&mut text, place, block, view, theme, index, said);
        if event.is_some() {
            asked = event;
        }
        picked |= clicked;
    }
    if let Some(event) = notes_drop(&mut text, block, view, theme, shot_from) {
        asked = Some(event);
    }
    if chosen {
        text.add_space(4.0);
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
        ui.painter().rect_stroke(rect, 6.0, egui::Stroke::new(1.0, theme.focus), egui::StrokeKind::Inside);
    }
    // The row itself chooses the block where nothing else took the click.
    let response = ui.interact(rect, egui::Id::new(("qnc_script_line", block.block.id)), Sense::click());
    picked |= response.clicked();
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
        ui.add_space(4.0);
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
    ui.add_space(4.0);
    for statement in waiting {
        egui::Frame::new().stroke(egui::Stroke::new(1.0, theme.border)).corner_radius(6.0).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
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
            ui.add_space(2.0);
            if qnc_ui_kit::chrome_button(ui, qnc_ui_text::text("writer.waiting_add"), true, false, style).on_hover_text(qnc_ui_text::text("writer.waiting_add_hint")).clicked() {
                asked = Some(ActionEvent::key(ADD_STATEMENT).with_target(statement.shot_id.clone()).at(PANEL));
            }
        });
        ui.add_space(6.0);
    }
    asked
}
