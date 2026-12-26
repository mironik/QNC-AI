//! The panel of writing the story (MA Script: the form is the script, the media are in a window
//! over it), laid out by its logic (user 2026-11-30: "premium", top down as the story is read):
//! a bar with the story's working title, its approved length, the length written and what is left
//! and the documents that leave the script; the anchor's lead above the story, outside it; the
//! story itself, OFFs and statements row by row, with the statements made in AI Media Assist that
//! wait beside it; a row of commands on the left and of the kinds of the project's script profile
//! on the right (NAJAVA, OFF, IZJAVA, STAND-UP, NETON ...); and at the bottom, where the other
//! forms have the source timeline, the frame the text is written and edited in. A text kind opens
//! the frame empty (a kind of the anchor once only, OFF numbered), a click on a text block puts
//! its text there, a clip kind opens the media window and the frame says what goes in. Which
//! kind is open is a view choice of this process (egui memory); the panel holds no other state,
//! reads nothing and gives catalog actions.

use eframe::egui::{self, Align, Id, Layout, Rect, RichText, Sense, Ui, UiBuilder, Vec2};
use qnc_action_event::ActionEvent;
use qnc_script::{seconds_label, KindSpec, Role, ScriptView, ADD_CLIP, CLEAR_EDITOR, DRAFT, EDITOR_NOTE, EDITOR_TEXT, EXPORT, OPEN_EXPORT, PANEL, SAVE_TEXT, SEND_STORY};
use qnc_text_source_editor::{Answer, Editor, EditorButton};

pub const MODULE_ID: &str = "qnc.module.script-writer-panel";

/// The width of a story button and the gap between them.
fn style_story_button() -> f32 {
    qnc_style::size("script_writer.story_button")
}
fn style_story_gap() -> f32 {
    qnc_style::size("script_writer.story_gap")
}
/// The frame of writing at the bottom: its height, and the widest its text is.
fn style_frame_height() -> f32 {
    qnc_style::size("script_writer.frame_height")
}
/// Whether the shots wanted under an OFF's text in the frame are open (a view choice).
const WANTED_OPEN: &str = "qnc_script_writer_wanted_open";
fn style_editor_width() -> f32 {
    qnc_style::size("script_writer.editor_width")
}
/// The column of the statements that wait, as wide as a poster of the pool.
fn style_waiting_width() -> f32 {
    qnc_style::size("script_writer.waiting_width")
}
/// The id the editor keeps its cursor under.
const EDITOR_ID: &str = "qnc_script_writer_editor";

fn open_id() -> Id {
    Id::new("qnc-script-writer-open")
}

/// The kind whose editor (or clip row) is open.
fn open_kind(ui: &Ui) -> Option<String> {
    ui.ctx().data(|data| data.get_temp::<Option<String>>(open_id())).flatten()
}

fn set_open_kind(ui: &Ui, kind: Option<String>) {
    ui.ctx().data_mut(|data| data.insert_temp(open_id(), kind));
}

/// Paints the panel over the whole of `ui`.
pub fn show(ui: &mut Ui, view: &ScriptView, theme: &qnc_desktop_theme::Theme) -> Option<ActionEvent> {
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, theme.bg);
    // The header of the story over everything while it is open (user 2026-12-01: the form of the
    // project is the Script's overlay, not a program of its own). Let go over an Ingest base, the
    // form closes: there is no project to write in.
    if let Some(event) = qnc_story_header_view::overlay(ui.ctx(), &view.header, theme) {
        if event.action_id == qnc_story_header::CANCEL && view.header.needed {
            if !qnc_ai_open::leave() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        return Some(event.at(qnc_script::PANEL));
    }
    // While the header is asked nothing of the form is under it: only the background, so the
    // form does not appear and go around its overlay.
    if view.header.alone {
        if view.header.saving {
            ui.centered_and_justified(|ui| ui.label(RichText::new(qnc_ui_text::text("header.title")).color(theme.text_muted).size(theme.font_ui + 2.0)));
        }
        return None;
    }
    let style = qnc_ui_kit::ChromeButtonStyle { text: theme.text, border: theme.border, focus: theme.focus, height: theme.chrome_control_height };
    let mut asked = None;
    // A block taken into the frame by a click opens the editor of its kind.
    let editing = view.editing.and_then(|id| view.kind_of(id)).map(|kind| kind.id.clone());
    let open = editing.clone().or_else(|| open_kind(ui));
    let open_spec = open.as_deref().and_then(|code| view.profile.as_ref()?.kind(code));
    let line = egui::Stroke::new(qnc_style::size("line.thin"), theme.border);

    // The bar on top: title, lengths, what leaves the script; under it what the script says.
    let said = !view.message.is_empty() || view.exported.is_some() || view.anchor_seconds > 0.0;
    let bar_height = theme.chrome_row_height + 12.0 + if said { theme.font_ui + 8.0 } else { 0.0 };
    let bar = Rect::from_min_size(rect.min, Vec2::new(rect.width(), bar_height));
    ui.painter().rect_filled(bar, 0.0, theme.surface);
    ui.painter().line_segment([bar.left_bottom(), bar.right_bottom()], line);
    let mut top = ui.new_child(UiBuilder::new().max_rect(bar.shrink2(Vec2::new(14.0, 6.0))).layout(Layout::top_down(Align::Min)));
    if let Some(event) = paint_header(&mut top, view, theme, style) {
        asked = Some(event);
    }

    // The frame of writing at the bottom, where the other forms have the source timeline.
    let frame_height = style_frame_height().min(rect.height() * 0.3);
    let frame = Rect::from_min_max(egui::pos2(rect.left(), rect.bottom() - frame_height), rect.max);
    ui.painter().rect_filled(frame, 0.0, theme.surface);
    ui.painter().line_segment([frame.left_top(), frame.right_top()], egui::Stroke::new(qnc_style::size("line.thin"), theme.focus));

    // Above it the row of commands (left) and of the kinds of the profile (right).
    let row_height = theme.chrome_control_height + 14.0;
    let row = Rect::from_min_max(egui::pos2(rect.left(), frame.top() - row_height), egui::pos2(rect.right(), frame.top()));
    ui.painter().line_segment([row.left_top(), row.right_top()], line);
    let mut buttons = ui.new_child(UiBuilder::new().max_rect(row.shrink2(Vec2::new(14.0, 0.0))).layout(Layout::left_to_right(Align::Center)));
    buttons.spacing_mut().item_spacing.x = style_story_gap();
    // The commands: what works on the whole story (user 2026-11-11: B-roll suggested by a button).
    // The skeleton: every statement that waits goes into the story in one command.
    if qnc_ui_kit::chrome_button(&mut buttons, qnc_ui_text::text("writer.skeleton"), !view.waiting.is_empty(), false, style).on_hover_text(qnc_ui_text::text("writer.skeleton_hint")).clicked() {
        asked = Some(ActionEvent::key(qnc_script::SKELETON).at(qnc_script::PANEL));
    }
    if let Some(event) = qnc_script_panel::broll_buttons(&mut buttons, view, style) {
        asked = Some(event);
    }
    buttons.with_layout(Layout::right_to_left(Align::Center), |buttons| {
        buttons.spacing_mut().item_spacing.x = style_story_gap();
        buttons.spacing_mut().interact_size = Vec2::new(style_story_button(), theme.chrome_control_height);
        let kinds: Vec<&KindSpec> = view.profile.iter().flat_map(|profile| &profile.kinds).collect();
        for kind in kinds.iter().rev() {
            // A kind of the anchor (NAJAVA, ODJAVA) goes in once; its button greys once it is there.
            let used = kind.role == Role::Anchor && view.blocks.iter().any(|row| row.block.kind == kind.id);
            let on = open.as_deref() == Some(kind.id.as_str());
            let cell = Vec2::new(style_story_button(), theme.chrome_control_height);
            let pressed = buttons.allocate_ui_with_layout(cell, Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| qnc_ui_kit::chrome_button(ui, &kind.short, !used, on, style).on_hover_text(&kind.label).clicked()).inner;
            if pressed {
                if kind.role == Role::Clip {
                    qnc_media_overlay::set_open(ui.ctx(), true);
                }
                set_open_kind(ui, Some(kind.id.clone()));
                // Another kind than the block in the frame: the frame starts empty.
                if editing.is_some() {
                    asked = Some(ActionEvent::key(CLEAR_EDITOR).at(PANEL));
                }
            }
        }
    });

    // The frame: the editor of the open kind, the row of a clip kind, or what to do.
    let width = style_editor_width().min(frame.width() - 28.0);
    let area = Rect::from_min_size(egui::pos2(frame.center().x - width / 2.0, frame.top() + 10.0), Vec2::new(width, frame.height() - 20.0));
    let mut panel = ui.new_child(UiBuilder::new().max_rect(area).layout(Layout::top_down(Align::Min)));
    panel.set_clip_rect(frame.intersect(ui.clip_rect()));
    match open_spec {
        Some(kind) => {
            // The editor takes the keyboard when it opens for a kind or for a block (user
            // 2026-11-03: the cursor has to be in the box at once).
            let shown = (kind.id.clone(), view.editing);
            let last = Id::new("qnc_script_writer_editor_for");
            if kind.role != Role::Clip && ui.ctx().data(|data| data.get_temp::<(String, Option<i64>)>(last)) != Some(shown.clone()) {
                qnc_text_source_editor::focus(ui.ctx(), EDITOR_ID);
            }
            ui.ctx().data_mut(|data| data.insert_temp(last, shown));
            let answer = if kind.role == Role::Clip { clip_row(&mut panel, kind, view, theme, style) } else { editor(&mut panel, kind, view, theme) };
            if let Some((event, close)) = answer {
                if close {
                    set_open_kind(ui, None);
                }
                asked = Some(event);
            }
        }
        None => {
            ui.ctx().data_mut(|data| data.remove::<(String, Option<i64>)>(Id::new("qnc_script_writer_editor_for")));
            panel.add_space(area.height() / 2.0 - theme.font_ui);
            panel.vertical_centered(|ui| ui.label(RichText::new(qnc_ui_text::text("writer.frame_hint")).color(theme.text_muted).size(theme.font_ui + 1.0)));
        }
    }

    // Between the bar and the row: the anchor's lead above the story, then the story with the
    // statements that wait beside it.
    let body = Rect::from_min_max(egui::pos2(rect.left(), bar.bottom()), egui::pos2(rect.right(), row.top()));
    let first_of_story = view.blocks.iter().position(|row| row.role != Some(Role::Anchor)).unwrap_or(view.blocks.len());
    let (leads, story) = view.blocks.split_at(first_of_story);
    let mut answer = |answer: Option<ActionEvent>, ui: &Ui| {
        if let Some(event) = answer {
            // Open shows the clip, or the composed SubSegment, where it is worked on: in place of
            // the source timeline in the media window (user 2026-11-03).
            if event.action_id == qnc_script::OPEN || event.action_id == qnc_script::WORD_CUE {
                qnc_media_overlay::set_open(ui.ctx(), true);
            }
            asked = Some(event);
        }
    };
    let mut lead = ui.new_child(UiBuilder::new().max_rect(body.shrink2(Vec2::new(14.0, 0.0))).layout(Layout::top_down(Align::Min)));
    lead.set_clip_rect(body.intersect(ui.clip_rect()));
    lead.spacing_mut().item_spacing.y = 0.0;
    // The shots of the blocks are numbered through the story.
    let mut shot_from = 0;
    for row in leads {
        lead.add_space(qnc_style::size("space.tight"));
        let event = qnc_script_panel::table::line(&mut lead, "script", row, view, theme, style, shot_from);
        shot_from += qnc_script_panel::block_shots(row, view);
        answer(event, ui);
    }
    let story_top = if leads.is_empty() { body.top() } else { lead.min_rect().bottom() + 4.0 };
    if !leads.is_empty() {
        ui.painter().line_segment([egui::pos2(body.left(), story_top), egui::pos2(body.right(), story_top)], line);
    }
    let waits = !view.waiting.is_empty();
    let story_right = if waits { body.right() - style_waiting_width() } else { body.right() };
    let list = Rect::from_min_max(egui::pos2(body.left() + 14.0, story_top + 4.0), egui::pos2(story_right - 14.0, body.bottom().max(story_top + 40.0)));
    let mut blocks = ui.new_child(UiBuilder::new().max_rect(list).layout(Layout::top_down(Align::Min)));
    blocks.set_clip_rect(list.intersect(ui.clip_rect()));
    egui::ScrollArea::vertical().id_salt("qnc_script_writer_blocks").auto_shrink([false, false]).show(&mut blocks, |list| {
        list.spacing_mut().item_spacing.y = 2.0;
        if view.blocks.is_empty() && view.waiting.is_empty() {
            list.add_space(qnc_style::size("space.normal"));
            list.label(RichText::new(qnc_ui_text::text("writer.story_empty")).color(theme.text_muted).size(theme.font_ui));
        }
        for row in story {
            let event = qnc_script_panel::table::line(list, "script", row, view, theme, style, shot_from);
            shot_from += qnc_script_panel::block_shots(row, view);
            answer(event, ui);
        }
    });
    if waits {
        let column = Rect::from_min_max(egui::pos2(story_right, story_top), egui::pos2(body.right(), body.bottom()));
        ui.painter().line_segment([column.left_top(), column.left_bottom()], line);
        let mut cards = ui.new_child(UiBuilder::new().max_rect(column.shrink(10.0)).layout(Layout::top_down(Align::Min)));
        cards.set_clip_rect(column.intersect(ui.clip_rect()));
        egui::ScrollArea::vertical().id_salt("qnc_script_writer_waiting").auto_shrink([false, false]).show(&mut cards, |cards| {
            let event = qnc_script_panel::table::waiting_cards(cards, &view.waiting, theme, style);
            answer(event, ui);
        });
    }
    ui.allocate_rect(rect, Sense::hover());
    asked
}

/// One row: the title and the lengths on the left (approved, written so far, and what is left or
/// how much it is over), the documents that leave the script on the right; under it what the
/// script says, or the link to the document written.
fn paint_header(ui: &mut Ui, view: &ScriptView, theme: &qnc_desktop_theme::Theme, style: qnc_ui_kit::ChromeButtonStyle) -> Option<ActionEvent> {
    let mut asked = None;
    let muted = |text: &str| RichText::new(text).color(theme.text_muted).size(theme.font_ui);
    let out = !view.blocks.is_empty() && !view.exporting;
    let total = view.total_seconds();
    let target = view.target_seconds;
    let dash = || "-".to_string();
    let lengths = [
        (qnc_ui_text::fill("writer.approved", &[("t", &target.map_or_else(dash, seconds_label))]), theme.text_muted),
        (qnc_ui_text::fill("writer.length", &[("t", &seconds_label(total))]), theme.text),
        match target.map(|target| target - total) {
            Some(left) if left < 0.0 => (qnc_ui_text::fill("writer.over", &[("t", &seconds_label(-left))]), theme.danger),
            Some(left) => (qnc_ui_text::fill("writer.left", &[("t", &seconds_label(left))]), theme.text_muted),
            None => (qnc_ui_text::fill("writer.left", &[("t", &dash())]), theme.text_muted),
        },
    ];
    ui.horizontal(|ui| {
        ui.set_height(theme.chrome_row_height);
        let title = view.title.as_deref().unwrap_or(qnc_ui_text::text("writer.untitled"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            // The documents: what leaves the script (user 2026-11-01). No recording here (user
            // 2026-11-29): the OFF is read and recorded in MA Audio.
            if qnc_ui_kit::chrome_button(ui, qnc_ui_text::text("script.send_story"), out, false, style).on_hover_text(qnc_ui_text::text("script.send_story_hint")).clicked() {
                asked = Some(ActionEvent::key(SEND_STORY).at(PANEL));
            }
            if qnc_ui_kit::chrome_button(ui, qnc_ui_text::text("script.draft"), out, false, style).on_hover_text(qnc_ui_text::text("script.draft_hint")).clicked() {
                asked = Some(ActionEvent::key(DRAFT).at(PANEL));
            }
            if qnc_ui_kit::chrome_button(ui, qnc_ui_text::text("script.copy"), !view.blocks.is_empty(), false, style).clicked() {
                ui.ctx().copy_text(view.text());
            }
            if qnc_ui_kit::chrome_button(ui, qnc_ui_text::text("writer.review"), out, false, style).on_hover_text(qnc_ui_text::text("script.export_hint")).clicked() {
                asked = Some(ActionEvent::key(EXPORT).at(PANEL));
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                // The header of the story is filled in its own form and is not shown here (user
                // 2026-11-30): only the working title.
                ui.label(RichText::new(title).color(theme.text).strong().size(theme.font_ui + 4.0));
                for (text, colour) in &lengths {
                    ui.add_space(qnc_style::size("space.loose"));
                    ui.label(RichText::new(text).color(*colour).size(theme.font_ui + 2.0));
                }
            });
        });
    });
    ui.horizontal(|ui| {
        if view.anchor_seconds > 0.0 {
            ui.label(muted(&qnc_ui_text::fill("writer.anchor", &[("anchor", &seconds_label(view.anchor_seconds))])));
        }
        if !view.message.is_empty() {
            ui.label(RichText::new(&view.message).color(if qnc_script::is_plain(&view.message) { theme.text_muted } else { theme.danger }).size(theme.font_ui));
        } else if let Some(file) = view.exported.as_deref() {
            let name = std::path::Path::new(file).file_name().map_or_else(|| file.to_string(), |name| name.to_string_lossy().into_owned());
            let link = egui::Label::new(RichText::new(qnc_ui_text::fill("script.exported", &[("file", &name)])).color(theme.focus).underline().size(theme.font_ui)).sense(Sense::click());
            if ui.add(link).on_hover_text(file).clicked() {
                asked = Some(ActionEvent::key(OPEN_EXPORT).at(PANEL));
            }
        }
    });
    asked
}

/// The editor of a text kind: its title (the numbered cue of the next block of the kind, or the
/// block taken into it), Save and Cancel. Gives the action and whether the editor closes.
fn editor(ui: &mut Ui, kind: &KindSpec, view: &ScriptView, theme: &qnc_desktop_theme::Theme) -> Option<(ActionEvent, bool)> {
    let written = !view.editor.trim().is_empty();
    let title = match view.editing.and_then(|id| view.blocks.iter().find(|row| row.block.id == id)) {
        Some(row) => qnc_ui_text::fill("writer.editing", &[("kind", &row.mark)]),
        None => next_mark(kind, view),
    };
    let buttons = [
        EditorButton { label: qnc_ui_text::text("common.save"), action_id: SAVE_TEXT, target: &kind.id, enabled: written, group: 0 },
        EditorButton { label: qnc_ui_text::text("common.cancel"), action_id: CLEAR_EDITOR, target: "", enabled: true, group: 0 },
    ];
    let info = qnc_ui_text::fill("script.editor_info", &[("words", &view.editor.split_whitespace().count().to_string()), ("length", &seconds_label(view.editor_seconds))]);
    // Beside an OFF's text the shots wanted for its covers: hidden while the OFF is written, a
    // button on the right of the frame's title row opens them (the frame keeps its height).
    let open = ui.ctx().data(|data| data.get_temp::<bool>(Id::new(WANTED_OPEN))).unwrap_or(false);
    let second = (kind.role == Role::Spoken).then(|| qnc_text_source_editor::Second { button: qnc_ui_text::text("writer.covers_button"), label: qnc_ui_text::text("writer.broll_note"), text: &view.editor_note, hint: qnc_ui_text::text("writer.broll_note_hint"), open });
    let editor = Editor { id: EDITOR_ID, title: &title, text: &view.editor, info: &info, hint: qnc_ui_text::text("script.editor_hint"), buttons: &buttons, second };
    match qnc_text_source_editor::show(ui, &editor, theme)? {
        Answer::SecondOpen(open) => {
            ui.ctx().data_mut(|data| data.insert_temp(Id::new(WANTED_OPEN), open));
            None
        }
        Answer::Text(text) => Some((ActionEvent::key(EDITOR_TEXT).with_target(text).at(PANEL), false)),
        Answer::Second(text) => Some((ActionEvent::key(EDITOR_NOTE).with_target(text).at(PANEL), false)),
        Answer::Button(action, target) => {
            let event = ActionEvent::key(&action).at(PANEL);
            Some((match target { Some(kind) => event.with_target(kind), None => event }, true))
        }
    }
}

/// The row of a clip kind: what goes in (the IN-OUT of the clip on the source timeline), the
/// media window to open again, Add and Cancel.
fn clip_row(ui: &mut Ui, kind: &KindSpec, view: &ScriptView, theme: &qnc_desktop_theme::Theme, style: qnc_ui_kit::ChromeButtonStyle) -> Option<(ActionEvent, bool)> {
    let mut asked = None;
    let say = if view.marks { qnc_ui_text::fill("writer.clip_title", &[("kind", &next_mark(kind, view))]) } else { qnc_ui_text::text("writer.clip_no_marks").to_string() };
    ui.label(RichText::new(say).color(if view.marks { theme.text } else { theme.text_muted }).size(theme.font_ui + 1.0));
    ui.add_space(qnc_style::size("space.small"));
    ui.horizontal(|ui| {
        if qnc_ui_kit::chrome_button(ui, qnc_ui_text::text("ma_script.media"), true, false, style).clicked() {
            qnc_media_overlay::set_open(ui.ctx(), true);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if qnc_ui_kit::chrome_button(ui, qnc_ui_text::text("common.cancel"), true, false, style).clicked() {
                asked = Some((ActionEvent::key(CLEAR_EDITOR).at(PANEL), true));
            }
            if qnc_ui_kit::strong_button(ui, qnc_ui_text::text("writer.clip_add"), view.marks, theme.accent, theme.chrome_control_height).clicked() {
                asked = Some((ActionEvent::key(ADD_CLIP).with_target(kind.id.clone()).at(PANEL), true));
            }
        });
    });
    asked
}

/// The bar in the media window (user 2026-11-02: "Dodaj u priču" belongs where the IN-OUT is
/// marked): a button per clip kind of the profile, the kind opened by its story button strong.
/// Adding closes the media window and the kind, back to the script.
pub fn show_clip_bar(ui: &mut Ui, view: &ScriptView, search: &qnc_transcript_panel::SearchView, theme: &qnc_desktop_theme::Theme) -> Option<ActionEvent> {
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, theme.surface);
    let style = qnc_ui_kit::ChromeButtonStyle { text: theme.text, border: theme.border, focus: theme.focus, height: theme.chrome_control_height };
    let open = open_kind(ui);
    let mut asked = None;
    let mut bar = ui.new_child(UiBuilder::new().max_rect(rect.shrink2(Vec2::new(12.0, 0.0))).layout(Layout::left_to_right(Align::Center)));
    // The search of the transcript above (user 2026-11-05: "Potraži: and a field").
    let searched = qnc_transcript_panel::search_field(&mut bar, search, theme);
    bar.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = style_story_gap();
        // No recording here (user 2026-11-29): a clip as the recording of the OFFs is MA Audio's.
        for kind in view.profile.iter().flat_map(|profile| &profile.kinds).filter(|kind| kind.role == Role::Clip).collect::<Vec<_>>().into_iter().rev() {
            let label = format!("+ {}", next_mark(kind, view));
            let enabled = view.marks && view.recording.is_none();
            let pressed = if open.as_deref() == Some(kind.id.as_str()) {
                qnc_ui_kit::strong_button(ui, &label, enabled, theme.accent, theme.chrome_control_height).clicked()
            } else {
                qnc_ui_kit::chrome_button(ui, &label, enabled, false, style).on_hover_text(&kind.label).clicked()
            };
            if pressed {
                asked = Some(ActionEvent::key(ADD_CLIP).with_target(kind.id.clone()).at(PANEL));
            }
        }
    });
    if asked.is_some() {
        set_open_kind(ui, None);
        qnc_media_overlay::set_open(ui.ctx(), false);
    }
    ui.allocate_rect(rect, Sense::hover());
    asked.or(searched)
}

/// The mark the next block of `kind` gets: its numbered cue (`OFF 3`) or its short mark.
fn next_mark(kind: &KindSpec, view: &ScriptView) -> String {
    if kind.cue.is_empty() {
        return kind.short.clone();
    }
    let n = view.blocks.iter().filter(|row| row.block.kind == kind.id).count() + 1;
    kind.cue.replace("{n}", &n.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(id: &str, cue: &str) -> KindSpec {
        serde_json::from_value(serde_json::json!({ "id": id, "label": id, "short": id.to_uppercase(), "role": "spoken", "counts": "story", "cue": cue })).unwrap()
    }

    #[test]
    fn the_next_block_of_a_numbered_kind_gets_the_next_number() {
        let view = ScriptView::default();
        assert_eq!(next_mark(&kind("off", "OFF {n}"), &view), "OFF 1");
        assert_eq!(next_mark(&kind("nat", ""), &view), "NAT");
    }
}
