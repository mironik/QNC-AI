use eframe::egui;

mod bar;
mod block;
mod button;
mod clip;
mod common;
mod dialog;
mod feedback;
mod field_row;
mod header;
mod number;
mod option_columns;
mod progress;
mod raster;
mod speech;
mod surface;
mod table;
mod text_field;
mod track;
mod two_way_switch;
mod window;
mod words;
pub use bar::*;
pub use block::{key, message, tag, text_block, timecode};
pub use number::{slider, stepper};
pub use table::{table_head, table_row, tree_row};
pub use clip::{clip_card, clip_width, picture, Clip, ClipPress, Dot};
pub use speech::speech;
pub use track::{axis, meters, AxisMark, AxisPress, Change, MarkKind, Part, Track};
pub use button::{button, button_in, danger_button, even_buttons, filled_button, main_button, small_button};
pub use feedback::{check_box, fill_block, on_dark, press_feedback, PRESS_FEEDBACK_KEY};
pub use field_row::{field_row, field_row_height, field_row_with_buttons};
pub use header::{header_name, header_online, header_steps, header_work, menu_items, menu_times, MenuTime, Step, Steps};
pub use surface::{card_frame, list_row, menu, panel_frame, rule, tab};
pub use progress::{chip, paint_progress, progress, progress_row};
pub use window::*;
pub use words::{done, error, heading, muted, plain, small, title, words};
pub use dialog::{answer_row, dialog_frame, dialog_shade, dialog_title};
pub use option_columns::*;
pub use raster::{paint_rgba_image, paint_rgba_image_filled};
pub use raster::paint_stream_frame;
pub use two_way_switch::show_two_way_switch;
pub use text_field::{row_field, search_field, text_area, text_field};

/// The thin frame of what the keyboard is on (a panel, a button, a tab), the same in every
/// form (user 2026-10-20: three pieces drew their own copy).
pub fn paint_focus(ui: &eframe::egui::Ui, rect: eframe::egui::Rect, focused: bool, color: eframe::egui::Color32) {
    if focused {
        // Thin and discreet (user 2026-10-24).
        let stroke = eframe::egui::Stroke::new(qnc_style::size("line.thin"), color.gamma_multiply(0.7));
        ui.painter().rect_stroke(rect, 0.0, stroke, eframe::egui::StrokeKind::Inside);
    }
}

pub fn style_standard_action_button_width() -> f32 {
    qnc_style::size("buttons.standard_action_button_width")
}
pub fn style_standard_action_button_gap() -> f32 {
    qnc_style::size("buttons.standard_action_button_gap")
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FormActionBarResponse {
    pub confirm_clicked: bool,
    pub cancel_clicked: bool,
    /// Where the two buttons are drawn (a form may frame the one the keyboard is on).
    pub confirm_rect: Option<egui::Rect>,
    pub cancel_rect: Option<egui::Rect>,
}

/// The one bar that confirms or cancels (a browser of folders, a sheet): the row of answers, the same everywhere.
pub fn show_form_action_bar(ui: &mut egui::Ui, confirm: &str, enabled: bool, cancel: &str) -> FormActionBarResponse {
    answer_row(ui, |ui| {
        let (yes, no) = (main_button(ui, confirm, enabled), button(ui, cancel, true, false));
        FormActionBarResponse { confirm_clicked: yes.clicked(), cancel_clicked: no.clicked(), confirm_rect: Some(yes.rect), cancel_rect: Some(no.rect) }
    })
}

