//! The QNC desktop (user 2026-12-26: "zajednicki desktop, ne aplikacija"; navigation on top, at the
//! bottom or down a side, set in Settings): the window, its navigation and an empty middle.
//!
//! It listens to system codes only (user 2026-12-26: "navigacija se zasniva na siframa, ista radnja
//! se moze pozvati tipkom, misem ili trackpadom, touch screenom"): a key gives a code through the
//! catalog (scope `desktop`, the preset of the user), a click or a touch gives the code of what it is
//! on, and [`App::act`] does it, never asking what device called.

#![windows_subsystem = "windows"]

use std::{path::PathBuf, time::{Duration, Instant}};

use eframe::egui;
use qnc_ai_open::How;
use qnc_desk_forms::DeskForms;
use qnc_tray::{OneCopy, Signal};
use qnc_action_event::ActionEvent;
use qnc_desk_navigation::{Item, Look};
use qnc_desk_place::Place;
use qnc_desktop_theme::{ShellLayoutContract, Theme};
use qnc_keyboard_shortcut::ShortcutCatalog;

const CATALOG: &str = include_str!("../../../contracts/qnc-keyboard-shortcuts.json");
/// The keys of the desktop in the catalog.
const SCOPE: &str = "desktop";
const READ_EVERY: Duration = Duration::from_secs(1);
/// How often the other programs' signals are looked at.
const LISTEN_EVERY: Duration = Duration::from_millis(200);

struct App {
    root: PathBuf,
    bar: qnc_title_bar::TitleBar,
    catalog: ShortcutCatalog,
    items: Vec<Item>,
    /// The action of the item chosen last.
    chosen: Option<String>,
    place: Place,
    read: Instant,
    look: Look,
    /// The forms in the middle, and the signals of the other programs that ask for one.
    forms: DeskForms,
    signals: Vec<(&'static str, Signal)>,
    front: qnc_window_front::WindowFront,
    /// The style the look was made with.
    styled: u64,
}

fn main() -> eframe::Result<()> {
    qnc_dev_diagnostics::log_panics("qnc-desk");
    let root = qnc_dev_diagnostics::resolve_qnc_root().unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    // One desktop runs for a root: a second one hands over what it was started for.
    let shown = std::env::args().skip_while(|arg| arg != qnc_ai_open::SHOW).nth(1);
    let first = shown.as_deref().unwrap_or(qnc_ai_open::PROJECTS).to_string();
    let _one = match OneCopy::take(&qnc_ai_open::one_name(&root)) {
        Ok(None) => {
            Signal::fire(&qnc_ai_open::signal(&root, &first));
            return Ok(());
        }
        one => one,
    };
    let signals = listen(&root);
    let catalog = ShortcutCatalog::from_json_str(CATALOG).unwrap_or_else(|error| panic!("qnc-desk: {error}"));
    let items = qnc_desk_navigation::items().unwrap_or_else(|error| panic!("qnc-desk: {error}"));
    let shell: ShellLayoutContract = qnc_desktop_theme::shell().clone();
    let theme = Theme::from_contract(&shell);
    qnc_form_window::run_with_own_bar("QNC Desktop", move |cc| {
        qnc_desktop_theme::apply(&cc.egui_ctx, &theme);
        let mut app = App::new(root, catalog, items, &theme);
        app.read_place();
        app.signals = signals;
        let ctx = cc.egui_ctx.clone();
        qnc_ai_open::hold(move || ctx.request_repaint());
        app.forms.show(&first, How::Plain);
        app
    })
}

/// The signals the other programs of this root give the desktop, one for each form.
fn listen(root: &std::path::Path) -> Vec<(&'static str, Signal)> {
    let mut signals = Vec::new();
    for name in qnc_ai_open::FORMS {
        match Signal::listen(&qnc_ai_open::signal(root, name)) {
            Ok(signal) => signals.push((name, signal)),
            Err(error) => qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("desktop does not listen for {name}: {error}")),
        }
    }
    signals
}

fn look_of(theme: &Theme) -> Look {
    Look { surface: theme.panel, text: theme.text, muted: theme.text_muted, mark: theme.accent, font: theme.font_ui }
}

impl App {
    fn new(root: PathBuf, catalog: ShortcutCatalog, items: Vec<Item>, theme: &Theme) -> Self {
        let look = look_of(theme);
        qnc_form_look::about(&["title_bar", "navigation", "colors"]);
        Self { bar: qnc_title_bar::TitleBar::new("QNC", root.clone()).with_settings().with_work(), forms: DeskForms::new(root.clone()), signals: Vec::new(), front: Default::default(), root, catalog, items, chosen: None, place: Place::Top, read: Instant::now(), look, styled: qnc_style::version() }
    }

    /// A setting that cannot be read leaves the navigation where it stands and is told in the log.
    fn read_place(&mut self) {
        self.read = Instant::now();
        match qnc_desk_place::chosen(&self.root) {
            Ok(place) => self.place = place,
            Err(error) => qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("desk navigation: {error}")),
        }
    }

    /// Does one system action, whatever device it came from.
    fn act(&mut self, ctx: &egui::Context, event: &ActionEvent) {
        // The gear opens Settings over the form; pressed again it closes them.
        if event.action_id == qnc_title_bar::SETTINGS_OPEN && self.forms.floats(qnc_ai_open::SETTINGS) {
            self.forms.close(qnc_ai_open::SETTINGS);
            ctx.request_repaint();
            return;
        }
        if self.bar.act(ctx, event) {
            return;
        }
        if self.items.iter().any(|item| item.action_id == event.action_id) {
            self.chosen = Some(event.action_id.clone());
            ctx.request_repaint();
        }
    }

    /// The forms asked for here and by the other programs; one asked from outside brings the window up.
    fn take_asked(&mut self, ctx: &egui::Context) {
        let asked: Vec<&str> = self.signals.iter().filter(|(_, signal)| signal.fired()).map(|(name, _)| *name).collect();
        for name in asked {
            self.forms.show(name, How::Plain);
            self.front.bring(ctx);
        }
        self.front.follow(ctx);
        self.forms.take_asked();
        let title = self.forms.title().map_or("QNC".to_string(), |form| format!("QNC   {form}"));
        self.bar.set_title(title);
    }

    fn show(&mut self, ctx: &egui::Context) {
        if self.styled != qnc_style::version() {
            self.styled = qnc_style::version();
            let theme = Theme::from_contract(qnc_desktop_theme::shell());
            qnc_desktop_theme::apply(ctx, &theme);
            self.look = look_of(&theme);
        }
        for action_id in qnc_key_intents::action_ids(ctx, &self.catalog, &[SCOPE], "") {
            self.act(ctx, &ActionEvent::key(action_id));
        }
        let mut asked = None;
        let Self { bar, items, chosen, place, look, .. } = self;
        bar.show_with(ctx, |ui, rect| {
            if *place == Place::Top {
                asked = qnc_desk_navigation::in_title_bar(ui, rect, items, chosen.as_deref(), look);
            }
        });
        let asked = asked.or(qnc_desk_navigation::beside(ctx, *place, items, chosen.as_deref(), look));
        if let Some(event) = asked {
            self.act(ctx, &event);
        }
        // What a form draws last (the timeline's A2) does not sit on the window's edge (user 2026-11-16).
        let fill = ctx.style().visuals.panel_fill;
        egui::TopBottomPanel::bottom("qnc-desk-bottom-margin").exact_height(qnc_title_bar::bottom_margin()).show_separator_line(false).frame(egui::Frame::NONE.fill(fill)).show(ctx, |_| {});
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(fill)).show(ctx, |ui| self.forms.draw(ui));
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.read.elapsed() >= READ_EVERY {
            self.read_place();
        }
        ctx.request_repaint_after(LISTEN_EVERY);
        self.take_asked(ctx);
        self.show(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> ShortcutCatalog {
        ShortcutCatalog::from_json_str(CATALOG).unwrap()
    }

    /// The desktop with one item `item` after `events`.
    fn after(catalog: ShortcutCatalog, item: &str, events: Vec<egui::Event>) -> (App, Vec<egui::ViewportCommand>) {
        let theme = Theme::from_contract(qnc_desktop_theme::shell());
        let items = vec![Item { action_id: item.into(), label: "One".into() }];
        let mut app = App::new(std::env::temp_dir(), catalog, items, &theme);
        app.place = Place::Left;
        let (ctx, mut commands) = (egui::Context::default(), Vec::new());
        for event in std::iter::once(None).chain(events.into_iter().map(Some)) {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 600.0))), events: event.into_iter().collect(), ..Default::default() };
            let output = ctx.run(input, |ctx| app.show(ctx));
            commands.extend(output.viewport_output.into_values().flat_map(|viewport| viewport.commands));
        }
        (app, commands)
    }

    fn key(name: &str) -> Vec<egui::Event> {
        let key = egui::Key::from_name(name).unwrap();
        vec![egui::Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers: egui::Modifiers::CTRL }]
    }

    fn click(x: f32, y: f32) -> Vec<egui::Event> {
        let pos = egui::pos2(x, y);
        let press = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        vec![egui::Event::PointerMoved(pos), press(true), press(false)]
    }

    #[test]
    fn a_key_and_a_click_call_the_same_action() {
        // A layout of the user; `play_pause` stands for the item's code, whose desktop scope a real item has.
        let mut keys = catalog();
        keys.presets.get_mut("default").unwrap().scopes.get_mut(SCOPE).unwrap().insert("play_pause".into(), Vec::new());
        let mine = r#"{"name":"Mine","base":"default","keys":{"window_minimize":[{"code":"KeyM","ctrl":true}],"play_pause":[{"code":"Digit1","ctrl":true}]}}"#;
        let keys = keys.with_layout(&qnc_keyboard_shortcut::KeyLayout::from_json("mine", mine).unwrap()).unwrap();
        let minimized = vec![egui::ViewportCommand::Minimized(true)];
        assert_eq!(after(keys.clone(), "play_pause", key("M")).1, minimized);
        assert_eq!(after(keys.clone(), "play_pause", click(1000.0 - 44.0 * 2.5, 15.0)).1, minimized);
        assert_eq!(after(keys.clone(), "play_pause", key("1")).0.chosen.as_deref(), Some("play_pause"));
        assert_eq!(after(keys.clone(), "play_pause", click(15.0, qnc_title_bar::height() + 15.0)).0.chosen.as_deref(), Some("play_pause"));
        let (app, commands) = after(keys, "play_pause", key("K"));
        assert!(app.chosen.is_none() && commands.is_empty(), "a key without a code does nothing");
    }

    #[test]
    fn every_item_of_the_navigation_has_its_code_in_the_catalog() {
        let catalog = catalog();
        for item in qnc_desk_navigation::items().unwrap() {
            assert!(catalog.actions.contains_key(&item.action_id), "{}", item.action_id);
        }
    }
}
