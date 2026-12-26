//! The QNC desktop (user 2026-12-26: "zajednicki desktop, ne aplikacija"; "to nisu paneli";
//! navigation on top, at the bottom or down a side, set in Settings): the window, its navigation and
//! an empty middle. The place of the navigation is read again every second, so a change in Settings
//! is seen at once.

#![windows_subsystem = "windows"]

use std::{path::PathBuf, time::{Duration, Instant}};

use eframe::egui;
use qnc_desk_navigation::{Item, Look};
use qnc_desk_place::Place;
use qnc_desktop_theme::{ShellLayoutContract, Theme};

const SHELL: &str = include_str!("../../../contracts/ui/shell.layout.json");
const READ_EVERY: Duration = Duration::from_secs(1);

struct App {
    root: PathBuf,
    bar: qnc_title_bar::TitleBar,
    items: Vec<Item>,
    chosen: usize,
    place: Place,
    read: Instant,
    look: Look,
}

fn main() -> eframe::Result<()> {
    qnc_dev_diagnostics::log_panics("qnc-desk");
    let root = qnc_dev_diagnostics::resolve_qnc_root().unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    let items = qnc_desk_navigation::items().unwrap_or_else(|error| panic!("qnc-desk: {error}"));
    let shell: ShellLayoutContract = serde_json::from_str(SHELL).unwrap_or_else(|error| panic!("shell.layout.json: {error}"));
    let theme = Theme::from_contract(&shell);
    qnc_form_window::run_with_own_bar("QNC Desktop", move |cc| {
        qnc_desktop_theme::apply(&cc.egui_ctx, &theme);
        let look = Look { surface: theme.panel, text: theme.text, muted: theme.text_muted, mark: theme.accent, font: theme.font_ui };
        let mut app = App { bar: qnc_title_bar::TitleBar::new("QNC", root.clone()), root, items, chosen: 0, place: Place::Top, read: Instant::now(), look };
        app.read_place();
        app
    })
}

impl App {
    /// A setting that cannot be read leaves the navigation where it stands and is told in the log.
    fn read_place(&mut self) {
        self.read = Instant::now();
        match qnc_desk_place::chosen(&self.root) {
            Ok(place) => self.place = place,
            Err(error) => qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("desk navigation: {error}")),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.read.elapsed() >= READ_EVERY {
            self.read_place();
        }
        ctx.request_repaint_after(READ_EVERY);
        let App { bar, items, chosen, place, look, .. } = self;
        let mut asked = None;
        bar.show_with(ctx, |ui, rect| {
            if *place == Place::Top {
                asked = qnc_desk_navigation::in_title_bar(ui, rect, items, *chosen, look);
            }
        });
        asked = asked.or(qnc_desk_navigation::beside(ctx, *place, items, *chosen, look));
        if let Some(at) = asked {
            *chosen = at;
            ctx.request_repaint();
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(ctx.style().visuals.panel_fill)).show(ctx, |_| {});
    }
}
