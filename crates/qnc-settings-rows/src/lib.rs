//! The rows of a settings panel (audit 2026-10-27: they lived in the Project form): the
//! title row, a section with its rule and title, a list's title with its search field.
//! The measures come from the form's layout contract, the colours from the one desktop
//! theme. Passive: it draws and reports clicks, it knows no form.

use eframe::egui::{self, RichText, Vec2};
use qnc_desktop_theme::Theme;
use serde::Deserialize;

/// The measures of a settings panel, from the form's layout contract.
#[derive(Debug, Clone, Deserialize)]
pub struct PanelMetrics {
    pub panel_pad: f32,
    pub title: String,
    pub subtitle: String,
    pub inner_pad_x: f32,
    pub inner_pad_y: f32,
    pub section_gap: f32,
    pub field_min_width: f32,
    pub group_title_font_size: f32,
}

/// The title row of a panel with a rule under it.
/// A list's title on the left of its row and a search field on the right (at least 120 wide),
/// with a hint while empty.
pub fn title_with_search(ui: &mut egui::Ui, title: egui::RichText, text: &mut String, width: f32) -> egui::Response {
    ui.label(title);
    let hint = qnc_ui_text::text("rows.search");
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.add(qnc_ui_kit::text_field(text).desired_width(width.max(120.0)).hint_text(hint))
    })
    .inner
}

pub fn panel_title_row(ui: &mut egui::Ui, title: &str, theme: &Theme) -> egui::Response {
    let width = ui.available_width();
    let output = ui.allocate_ui_with_layout(Vec2::new(width, theme.chrome_row_height), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.spacing_mut().button_padding = Vec2::new(8.0, 2.0);
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
        let (pad_x, pad_y) = (theme.chrome_pad_x as i8, theme.chrome_pad_y as i8);
        egui::Frame::NONE
            .fill(theme.bg)
            .inner_margin(egui::Margin { left: pad_x, right: pad_x, top: pad_y, bottom: pad_y })
            .show(ui, |ui| {
                ui.set_min_size(Vec2::new(ui.available_width(), theme.chrome_control_height));
                ui.set_max_height(theme.chrome_control_height);
                ui.label(qnc_ui_kit::heading(title));
            });
    });
    let rect = output.response.rect;
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, egui::Stroke::new(qnc_style::size("line.thin"), theme.border));
    output.response
}

/// A section: a rule, its title in capitals, then its contents.
pub fn section(ui: &mut egui::Ui, width: f32, title: &str, metrics: &PanelMetrics, theme: &Theme, add_contents: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(qnc_style::size("space.normal"));
    let (y, x0) = (ui.cursor().top(), ui.min_rect().left());
    ui.painter().hline(egui::Rangef::new(x0, x0 + width), y, egui::Stroke::new(qnc_style::size("line.thin"), theme.border));
    ui.add_space(qnc_style::size("space.wide"));
    ui.set_max_width(width);
    ui.label(RichText::new(title.to_uppercase()).size(metrics.group_title_font_size).strong().color(theme.text_muted));
    ui.add_space(metrics.section_gap);
    add_contents(ui);
}

