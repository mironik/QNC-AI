//! The Ingest form on the desktop board (rule 11: a form is only a layout grid of panels).
//! Each place of the board gets its public panel with the Ingest layout's measures and
//! texts and the state of the Ingest view; the panel's answer becomes an Ingest intent.

use eframe::egui::{self, Rect, Ui};

use qnc_ingest_application::{
    action_ids, timeline_intent_to_ingest_intent, ClipFilter, IngestIntent, IngestPayload, IngestViewModel, SourceKind,
};
use qnc_ingest_layout::{theme::Theme, IngestContracts};

mod panels;

/// Ingest's source browser alone in `rect` (sources, folders, Select and Cancel), for a window that
/// lets the user pick a source that is no card (QNC-AI's import of a folder, user 2026-11-13).
/// `cameras` names the camera of a disk by its volume serial: it is written beside the disk.
pub fn source_browser(
    ui: &mut Ui,
    rect: Rect,
    contracts: &IngestContracts,
    theme: &Theme,
    view: &IngestViewModel,
    cameras: &std::collections::BTreeMap<String, String>,
) -> Option<IngestIntent> {
    panels::browser(ui, rect, contracts, theme, view, cameras)
}

/// Ingest on the one desktop board: preview in the monitor, pool tabs and transport in the
/// head row, the source browser in the body, the clip cards on the right, the source
/// timeline in the dock; drawn in `frame`. Each is a panel floating
/// in the desktop (`qnc-float-panels`): the user moves and resizes it.
pub fn render_desktop(
    ui: &mut Ui,
    frame: &mut qnc_board::Frame<'_>,
    contracts: &IngestContracts,
    theme: &Theme,
    view: &IngestViewModel,
) -> Option<IngestIntent> {
    let faces = theme.board_faces();
    // The panel the keyboard is on has a thin frame (the dock buttons are part of the source timeline).
    let framed = |intent, ui: &Ui, rect, panels: &[&str]| {
        qnc_ui_kit::paint_focus(ui, rect, panels.iter().any(|panel| view.focus.is(panel)), theme.focus);
        intent
    };
    let mut place = |ui: &mut Ui, block: &str, rect: Rect| match block {
        "preview" => panels::preview(ui, rect, contracts, theme, view),
        "pool-head" => framed(panels::pool_tabs(ui, rect, contracts, theme, view), ui, rect, &[qnc_focus_walk::POOL_TABS]),
        "transport" => qnc_transport_panel::show(ui, rect, theme, contracts.ingest.pool_head.tab_gap).map(|action| IngestIntent::empty(&action)),
        "source-browser" => framed(panels::browser(ui, rect, contracts, theme, view, &Default::default()), ui, rect, &[qnc_focus_walk::SOURCE_KINDS, qnc_focus_walk::BROWSER, qnc_focus_walk::BROWSER_BUTTONS]),
        "clip-cards" => framed(panels::pool(ui, contracts, theme, view), ui, rect, &[qnc_focus_walk::CARDS]),
        "source-dock" => framed(panels::source_dock(ui, contracts, theme, view), ui, rect, &[qnc_focus_walk::SOURCE_TIMELINE, qnc_focus_walk::SOURCE_BUTTONS]),
        _ => None,
    };
    let mut answer = None;
    qnc_board::show_surface_in_frame(ui, frame, |ui| {
        let room = ui.available_rect_before_wrap();
        answer = qnc_float_panels::show_form(ui, room, &form_panels(contracts, room), |name| faces.named(name), &mut place);
    });
    answer
}

/// The panels of Ingest and where they stand before the user moves them.
fn form_panels(contracts: &IngestContracts, room: Rect) -> Vec<qnc_float_panels::FormPanel> {
    use qnc_board::Layout;
    let (sizes, text) = (contracts.board_sizes(), qnc_ui_text::text);
    let tiles = qnc_float_panels::tiles(room, &sizes, None);
    let monitor = Layout::block("preview").split_place_below("preview", "transport", sizes.head_height).with_face("left");
    let source = Layout::block("source-browser").split_place_above("source-browser", "pool-head", sizes.head_height).with_face("left");
    [("monitor", text("panel.name.monitor"), tiles.monitor, monitor), ("source", text("panel.name.source"), tiles.under, source), ("clips", text("panel.name.clips"), tiles.right, Layout::block("clip-cards").with_face("right")), ("timeline", text("panel.name.timeline"), tiles.dock, Layout::block("source-dock").with_face("bg"))]
        .map(|(key, title, place, layout)| qnc_float_panels::FormPanel { key: format!("ingest.{key}"), title: title.into(), place, layout })
        .into()
}
