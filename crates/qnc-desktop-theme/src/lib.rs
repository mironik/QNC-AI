//! The one desktop theme (user rule 2026-09-30: the Ingest and editorial copies became
//! one piece): the shell layout model (colours and chrome measures of
//! `contracts/ui/shell.layout.json`), the theme made from it, the fonts and visuals it
//! applies, and the faces of the desktop board. Passive: it knows no application.

use eframe::egui::{self, Color32, FontFamily, FontId, Stroke, TextStyle, Visuals};

use serde::Deserialize;

/// The shell layout with the style laid into it (`qnc-style`; user 2026-12-26: "moras imati definiran stil
/// za sve na jednom mjestu"): the layout says what there is, the style how it looks.
pub fn shell_layout_json() -> String {
    let mut shell: serde_json::Value = serde_json::from_str(include_str!("../../../contracts/ui/shell.layout.json")).unwrap_or_else(|error| panic!("contracts/ui/shell.layout.json: {error}"));
    shell["colors"] = qnc_style::part("colors");
    shell["theme_metrics"] = qnc_style::part("controls");
    qnc_style::dress(&mut shell["shell_metrics"], "footer");
    shell.to_string()
}

/// The look as the style says it now; read again only when the style changed (while it is edited).
pub fn shell() -> &'static ShellLayoutContract {
    static SHELL: std::sync::Mutex<Option<(u64, &'static ShellLayoutContract)>> = std::sync::Mutex::new(None);
    let version = qnc_style::version();
    let mut read = SHELL.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    match *read {
        Some((of, shell)) if of == version => shell,
        _ => {
            let shell: &'static ShellLayoutContract = Box::leak(Box::new(serde_json::from_str(&shell_layout_json()).unwrap_or_else(|error| panic!("the shell layout: {error}"))));
            *read = Some((version, shell));
            shell
        }
    }
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub bg: Color32,
    pub panel: Color32,
    pub panel_alt: Color32,
    pub border: Color32,
    pub border_soft: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub focus: Color32,
    pub danger: Color32,
    pub input_bg: Color32,
    pub surface: Color32,
    pub surface_alt: Color32,
    pub black: Color32,
    pub font_ui: f32,
    pub font_timecode: f32,
    pub chrome_row_height: f32,
    pub chrome_control_height: f32,
    pub chrome_pad_x: f32,
    pub chrome_pad_y: f32,
    /// The colours of media: waves, audio lanes, the meter, the focus of a timeline and the dots
    /// of a card (user 2026-11-15: QNC-AI clean, graphite; QNC keeps its own).
    pub media: MediaColors,
}

impl Theme {
    pub fn from_contract(shell: &ShellLayoutContract) -> Self {
        let colors = &shell.colors;
        Self {
            bg: rgb(colors.bg),
            panel: rgb(colors.surface),
            panel_alt: rgb(colors.surface),
            border: rgb(colors.border),
            border_soft: rgb(colors.border).linear_multiply(0.65),
            text: rgb(colors.text),
            text_muted: rgb(colors.muted),
            accent: rgb(colors.accent),
            focus: rgb(colors.focus),
            danger: rgb(colors.danger),
            input_bg: rgb(colors.surface),
            surface: rgb(colors.surface),
            surface_alt: rgb(colors.raised),
            black: rgb(qnc_style::colour("colors.field")),
            font_ui: shell.theme_metrics.font_ui,
            font_timecode: shell.theme_metrics.font_timecode,
            chrome_row_height: shell.theme_metrics.chrome_row_height,
            chrome_control_height: shell.theme_metrics.chrome_control_height,
            chrome_pad_x: f32::from(shell.theme_metrics.chrome_pad_x),
            chrome_pad_y: f32::from(shell.theme_metrics.chrome_pad_y),
            media: colors.media.clone().unwrap_or_default(),
        }
    }
}

/// The colour of an error line (one for every form; the Project form had its own).
pub fn danger() -> Color32 {
    rgb(shell().colors.danger)
}

/// The background of text between IN and OUT: a dark, half transparent orange-yellow, white
/// text on it well seen (user 2026-11-20: grey under white letters had little contrast).
pub fn text_marked() -> Color32 {
    rgba(shell().colors.text_marked)
}

/// The colour of a status line that says work is done (an export written).
pub fn done() -> Color32 {
    rgb(shell().colors.done)
}

/// The colour of the total length of a story in the head of the segment panel (gui-kit C15: it
/// was the panel's own).
pub fn total_text() -> Color32 {
    rgb(shell().colors.total_text)
}

/// The letters of the system (user 2026-12-28: "Segoe UI"), named by the style (`letters.file`) and read from where the
/// system keeps them. Digits stand equally wide in them, so a time code takes the same. On a computer without them the
/// letters built into the program stay.
fn system_letters(ctx: &egui::Context) {
    let given = egui::Id::new("qnc-system-letters");
    if ctx.data(|data| data.get_temp::<bool>(given)).is_some() {
        return;
    }
    ctx.data_mut(|data| data.insert_temp(given, true));
    let said = qnc_style::part("letters.file");
    let (Some(file), Some(windows)) = (said.as_str(), std::env::var_os("WINDIR")) else { return };
    let Ok(letters) = std::fs::read(std::path::Path::new(&windows).join("Fonts").join(file)) else { return };
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("system".into(), std::sync::Arc::new(egui::FontData::from_owned(letters)));
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts.families.entry(family).or_default().insert(0, "system".into());
    }
    ctx.set_fonts(fonts);
}

/// The one look every window, form and resource is drawn on (user 2026-12-27: "svi resursi zasnivani na
/// zajednickom stilu"): the letters, the spaces, the colours and the states are the style's.
pub fn apply(ctx: &egui::Context, theme: &Theme) {
    use qnc_style::size;
    system_letters(ctx);
    // Read by the gui-kit's buttons (`qnc_ui_kit::PRESS_FEEDBACK_KEY`).
    ctx.data_mut(|data| data.insert_temp(egui::Id::new("qnc-press-feedback"), theme.media.press_feedback));
    let mut style = (*ctx.style()).clone();
    let font = |size: f32| FontId::new(size, FontFamily::Proportional);
    style.text_styles = [
        (TextStyle::Heading, font(size("text.title"))),
        (TextStyle::Body, font(theme.font_ui)),
        (TextStyle::Button, font(theme.font_ui)),
        (TextStyle::Small, font(size("text.label"))),
        (TextStyle::Monospace, font(theme.font_timecode)),
    ]
    .into();
    style.spacing.item_spacing = egui::vec2(size("space.normal"), size("space.small"));
    style.spacing.button_padding = egui::vec2(theme.chrome_pad_x, theme.chrome_pad_y);
    style.spacing.icon_width = size("controls.check_size");

    let line = |colour: Color32| Stroke::new(size("line.thin"), colour);
    let corner = |name: &str| egui::CornerRadius::same(size(name) as u8);
    let mut visuals = Visuals::dark();
    visuals.panel_fill = theme.bg;
    visuals.window_fill = theme.surface;
    visuals.window_stroke = Stroke::new(size("line.strong"), theme.focus);
    visuals.window_corner_radius = corner("corner.window");
    visuals.menu_corner_radius = corner("corner.control");
    visuals.window_shadow = egui::Shadow::NONE;
    visuals.popup_shadow = egui::Shadow::NONE;
    visuals.extreme_bg_color = theme.black;
    visuals.faint_bg_color = theme.surface;
    visuals.code_bg_color = theme.surface_alt;
    visuals.hyperlink_color = theme.accent;
    visuals.override_text_color = Some(theme.text);
    visuals.selection.bg_fill = theme.accent.linear_multiply(0.35);
    visuals.selection.stroke = line(theme.accent);
    visuals.text_cursor.stroke = Stroke::new(size("line.strong"), theme.text);
    let widgets = &mut visuals.widgets;
    for (state, fill, ink, rim) in [
        (&mut widgets.noninteractive, theme.surface, theme.text_muted, theme.border),
        (&mut widgets.inactive, theme.surface, theme.text, theme.border),
        (&mut widgets.hovered, theme.surface_alt, theme.text, theme.accent),
        (&mut widgets.active, theme.surface_alt, theme.text, theme.accent),
        (&mut widgets.open, theme.surface_alt, theme.text, theme.accent),
    ] {
        (state.bg_fill, state.weak_bg_fill) = (fill, fill);
        (state.fg_stroke, state.bg_stroke) = (line(ink), line(rim));
        (state.corner_radius, state.expansion) = (corner("corner.control"), 0.0);
    }
    style.visuals = visuals;
    ctx.set_style(style);
}

/// The look of Settings and Projects: the same as everywhere.
pub fn apply_settings_look(ctx: &egui::Context, theme: &Theme) {
    apply(ctx, theme);
}

/// A colour of a layout contract (`[r, g, b]`) as egui draws it; the one conversion of the gui-kit.
pub fn rgb(value: [u8; 3]) -> Color32 {
    Color32::from_rgb(value[0], value[1], value[2])
}

/// The same with its opacity (`[r, g, b, a]`).
pub fn rgba([r, g, b, a]: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}


impl Theme {
    /// The faces of the desktop board: the board, the left column, the right panel and
    /// the divider between them.
    pub fn board_faces(&self) -> qnc_board::BoardFaces {
        qnc_board::BoardFaces { bg: self.bg, left: self.surface, right: self.bg, divider: self.border_soft }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ShellLayoutContract {
    pub layout_id: String,
    pub colors: ShellColors,
    pub theme_metrics: ShellThemeMetrics,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ShellThemeMetrics {
    pub font_ui: f32,
    pub font_timecode: f32,
    pub chrome_row_height: f32,
    pub chrome_control_height: f32,
    pub chrome_pad_x: i8,
    pub chrome_pad_y: i8,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ShellColors {
    pub bg: [u8; 3],
    pub surface: [u8; 3],
    pub raised: [u8; 3],
    pub border: [u8; 3],
    pub text: [u8; 3],
    pub muted: [u8; 3],
    pub accent: [u8; 3],
    pub focus: [u8; 3],
    /// An error, work done, the text between IN and OUT, the total length of a story.
    pub danger: [u8; 3],
    pub done: [u8; 3],
    pub text_marked: [u8; 4],
    pub total_text: [u8; 3],
    pub window: WindowLook,
    pub timeline: TimelineColors,
    pub card: CardColors,
    /// The colours of media (QNC-AI gives them; without them QNC's own).
    #[serde(default)]
    pub media: Option<MediaColors>,
}

/// The colours of a log read on screen (the diagnostics tool): the header row, the lines and an
/// error under them (gui-kit C15: they were the tool's own).
#[derive(Debug, Clone, Copy)]
pub struct LogColours {
    pub header: Color32,
    pub text: Color32,
    pub error: Color32,
}

pub fn log_colours() -> LogColours {
    LogColours { header: Color32::from_rgb(220, 225, 232), text: Color32::from_rgb(205, 210, 218), error: Color32::from_rgb(255, 170, 120) }
}

/// The colours of media in a form: the audio lanes and their waves, the focus and cut of a
/// timeline, the zones of the level meter and the dots and tick of a media card (user 2026-11-15:
/// "minimalistički premium", QNC-AI graphite; the default is QNC's own, unchanged).
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MediaColors {
    pub lane: [u8; 3],
    pub wave: [u8; 3],
    pub wave_zoom: [u8; 3],
    pub timeline_focus: [u8; 3],
    pub lane_taken: [u8; 3],
    pub meter: [[u8; 3]; 3],
    pub dot_ready: [u8; 3],
    pub dot_original_ready: [u8; 3],
    pub dot_pending: [u8; 3],
    pub dot_error: [u8; 3],
    pub check_on: [u8; 3],
    /// The lines of -18, -9 and -1 dBFS in an audio lane (RGBA) and the level curve.
    pub level_marks: [[u8; 4]; 3],
    pub level_curve: [u8; 3],
    /// The amplitude on a dB scale from the lane's bottom instead of the mirrored peak.
    #[serde(default)]
    pub wave_amplitude: bool,
    /// The line between an audio lane and the picture (none without it).
    #[serde(default)]
    pub lane_divider: Option<[u8; 3]>,
    /// A lane not taken muted, the taken one bright.
    #[serde(default)]
    pub lane_quiet: bool,
    /// Buttons lighter under the pointer, while pressed and a moment after a click.
    #[serde(default)]
    pub press_feedback: bool,
}

impl Default for MediaColors {
    fn default() -> Self {
        Self {
            lane: [17, 103, 88],
            wave: [132, 214, 158],
            wave_zoom: [80, 190, 148],
            timeline_focus: [255, 180, 60],
            lane_taken: [240, 200, 40],
            meter: [[70, 190, 110], [230, 200, 60], [220, 60, 50]],
            dot_ready: [0x30, 0xd1, 0x58],
            dot_original_ready: [0x0a, 0x84, 0xff],
            dot_pending: [0xff, 0xd6, 0x0a],
            dot_error: [0xff, 0x45, 0x3a],
            check_on: [0xff, 0x95, 0x00],
            level_marks: [[220, 230, 225, 70], [240, 200, 40, 150], [220, 60, 50, 170]],
            level_curve: [235, 235, 235],
            wave_amplitude: false,
            lane_divider: None,
            lane_quiet: false,
            press_feedback: false,
        }
    }
}

/// The look of every QNC-AI window (user 2026-12-26: "postavke prozor se stopio sa desktopom"): its
/// title bar stands out of what is under it and a line goes round a window that is not maximized.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowLook {
    pub title_bar: [u8; 3],
    /// The row of the menu under the header.
    pub menu_row: [u8; 3],
    pub border: [u8; 3],
    pub border_width: f32,
    pub close_hover: [u8; 3],
    pub close_mark: [u8; 3],
}

/// The marks of a timeline.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimelineColors {
    pub shot_range: [u8; 3],
    pub in_out_dim: [u8; 4],
    pub used: [u8; 4],
    pub lane_silent: [u8; 3],
    pub marker_hover: [u8; 3],
    pub cut: [u8; 3],
    pub cut_side: [u8; 3],
    pub unheard: [u8; 4],
}

/// The tick and the remove button of a media card.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardColors {
    pub check_mark: [u8; 3],
    pub check_off: [u8; 4],
    pub check_off_rim: [u8; 4],
    pub remove_fill: [u8; 4],
    pub remove_mark: [u8; 4],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_stands_out_of_what_is_under_it() {
        let colors = &shell().colors;
        let light = |c: [u8; 3]| c.iter().map(|v| i32::from(*v)).sum::<i32>() / 3;
        // Black over the lightest of the grounds (user 2026-12-28: "header neka bude crn").
        assert!(light(colors.window.title_bar) < light(colors.bg) && light(colors.window.menu_row) > light(colors.raised), "the header and the row of its menu");
        assert!(light(colors.window.border) - light(colors.bg) >= 80 && colors.window.border_width >= 1.0, "the line round it");
    }
}
