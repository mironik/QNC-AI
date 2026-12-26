//! The QNC desktop (moved unchanged out of `qnc-app`, user rule 2026-09-30: everything is
//! a block): the shell layout model, the surfaces of the registered applications, their
//! activation, and one layout with the surface of the active application over the footer block.
//! The shared desktop of QNC-AI (user 2026-12-26): its head holds the roles and the steps of the
//! role chosen (`qnc-desktop-tabs`, drawn by `qnc-desktop-head`); every form stays as it was left
//! when another is shown, and a form that would open the next program asks for it here
//! (`qnc_ai_open::hold`).

mod paint_rate;

use std::{
    collections::HashMap,
    env,
    path::{Path, PathBuf},
    time::Duration,
};

use eframe::egui::{self, Color32, FontFamily, FontId, RichText, Sense, TextStyle, Vec2};
use qnc_contracts::validate_ui_layout_contract_json;
use qnc_project_close::CloseProjectComponent;
use qnc_desktop_head::HeadIntent;
use qnc_desktop_tabs::{Project, Roles, Watcher};
use qnc_shell_desktop_api::{EmbeddedAppFactory, ShellDesktopApp};
use qnc_shell_footer::{FooterInput, FooterIntent, FooterStyle, Palette, ThemeId};
use qnc_app_registry::{AppManifest, AppRegistry};
use serde::Deserialize;

const SHELL_LAYOUT_JSON: &str = include_str!("../../../contracts/ui/shell.layout.json");

#[derive(Debug, Clone, Deserialize)]
pub struct ShellLayoutContract {
    pub layout_id: String,
    pub application_tabs: Vec<String>,
    shell_metrics: ShellMetrics,
    theme_metrics: ThemeMetrics,
    colors: ThemeColors,
}

impl ShellLayoutContract {
    pub fn load_embedded() -> Result<Self, String> {
        let report =
            validate_ui_layout_contract_json("contracts/ui/shell.layout.json", SHELL_LAYOUT_JSON);
        if !report.is_ok() {
            return Err(report.errors.join("; "));
        }

        let layout = serde_json::from_str::<Self>(SHELL_LAYOUT_JSON)
            .map_err(|error| format!("shell layout parse failed: {error}"))?;
        if layout.layout_id != "qnc.ui.shell" {
            return Err(format!("unexpected shell layout id '{}'", layout.layout_id));
        }
        if layout.application_tabs.is_empty() {
            return Err("shell layout has no application_tabs".to_string());
        }
        if layout.shell_metrics.footer_height <= 0.0
            || layout.theme_metrics.font_ui <= 0.0
            || layout.theme_metrics.chrome_control_height <= 0.0
        {
            return Err("shell layout metrics must be positive".to_string());
        }
        Ok(layout)
    }
}

#[derive(Debug, Clone, Deserialize)]
struct ShellMetrics {
    footer_height: f32,
}

#[derive(Debug, Clone, Deserialize)]
struct ThemeMetrics {
    font_ui: f32,
    chrome_pad_x: i8,
    chrome_control_height: f32,
}

#[derive(Debug, Clone, Deserialize)]
struct ThemeColors {
    bg: [u8; 3],
    surface: [u8; 3],
    raised: [u8; 3],
    border: [u8; 3],
    text: [u8; 3],
    muted: [u8; 3],
    accent: [u8; 3],
    focus: [u8; 3],
}

/// The desktop: the surface of the active application over the footer.
pub struct QncShell {
    layout: ShellLayoutContract,
    qnc_root: PathBuf,
    executable_dir: PathBuf,
    app_registry: AppRegistry,
    embedded_factories: HashMap<String, EmbeddedAppFactory>,
    embedded_apps: HashMap<String, Box<dyn ShellDesktopApp>>,
    active_tab: String,
    theme_id: ThemeId,
    status: String,
    /// The title bar of the window, with the roles.
    bar: qnc_title_bar::TitleBar,
    roles: Roles,
    /// The active project, read again from its database.
    project: Project,
    /// Reads the project on its own thread (the desktop never waits on the database).
    watch: Option<Watcher>,
    /// The first read of the project opened the step to start on.
    started: bool,
    /// The step shown before this one (a form that is left goes back to it).
    before: Option<String>,
    /// The program on an external screen (laptop + HDMI), its own process.
    program_output: qnc_program_output::ProgramOutput,
    paint_rate: paint_rate::PaintRate,
}

/// How often the active project is read again (the database is the truth).
const PROJECT_REREAD: Duration = Duration::from_secs(1);

impl QncShell {
    /// `factories` maps a registered `desktop_entry` to the public surface of its application.
    pub fn new(
        layout: ShellLayoutContract,
        qnc_root: PathBuf,
        app_registry: AppRegistry,
        factories: HashMap<String, EmbeddedAppFactory>,
        roles: Roles,
    ) -> Self {
        let active_tab = roles.project_tab.clone();
        Self {
            bar: qnc_title_bar::TitleBar::new("QNC", &qnc_root).with_work(),
            roles,
            project: Project::default(),
            watch: None,
            started: false,
            before: None,
            layout,
            executable_dir: env::current_exe()
                .ok()
                .and_then(|path| path.parent().map(Path::to_path_buf))
                .unwrap_or_default(),
            qnc_root,
            app_registry,
            embedded_factories: factories,
            embedded_apps: HashMap::new(),
            active_tab,
            theme_id: ThemeId::Dark,
            status: String::new(),
            program_output: qnc_program_output::ProgramOutput::default(),
            paint_rate: Default::default(),
        }
    }

    fn activate_tab(&mut self, tab_id: &str) {
        let Some(app) = self.app_registry.find(tab_id).cloned() else {
            self.status = qnc_ui_text::fill("shell.app_not_registered", &[("tab", tab_id)]);
            return;
        };

        if app.host_mode == "embedded_public_api" {
            if self.ensure_embedded_component(&app) {
                if self.active_tab != tab_id {
                    // Only one surface is shown; a hidden one must not keep a player
                    // reading the media while another plays.
                    if let Some(previous) = self.embedded_apps.get_mut(&self.active_tab) {
                        previous.on_deactivated();
                    }
                }
                if self.active_tab != tab_id {
                    self.before = Some(std::mem::replace(&mut self.active_tab, tab_id.to_string()));
                }
                self.roles.shown(tab_id);
                if let Some(component) = self.embedded_apps.get_mut(tab_id) {
                    component.on_activated();
                }
                self.status = qnc_ui_text::fill("shell.app_active", &[("app", &app.label)]);
            }
        } else {
            self.status = qnc_ui_text::fill("shell.app_no_entry", &[("app", &app.label), ("id", &app.application_id)]);
        }
    }

    fn ensure_embedded_component(&mut self, app: &AppManifest) -> bool {
        if self.embedded_apps.contains_key(&app.tab_id) {
            return true;
        }

        let Some(factory) = self.embedded_factories.get(&app.desktop_entry).copied() else {
            self.status = qnc_ui_text::fill("shell.no_embedded_adapter", &[("app", &app.label), ("entry", &app.desktop_entry)]);
            return false;
        };

        match (factory.create)(self.qnc_root.clone()) {
            Ok(component) => {
                self.embedded_apps.insert(app.tab_id.clone(), component);
                self.status = qnc_ui_text::fill("shell.app_opened", &[("app", &app.label)]);
                true
            }
            Err(error) => {
                self.status = qnc_ui_text::fill("shell.app_not_opened", &[("app", &app.label), ("error", &error)]);
                false
            }
        }
    }

    /// The programs whose forms this desktop holds.
    pub fn programs(&self) -> Vec<String> {
        self.app_registry.entries().iter().filter(|app| self.can_activate_in_shell(app)).filter_map(|app| app.standalone_executable.clone()).collect()
    }

    /// Whether the step showing `tab` can be opened now: a project is open and its form is here.
    fn can_open(&self, tab: &str) -> bool {
        self.project.name.is_some() && self.app_registry.find(tab).is_some_and(|app| self.can_activate_in_shell(app))
    }

    /// Opens a step. The Script goes the way of "Idi na Script": over an Ingest base it is the
    /// user's story of that base, or the header that makes one.
    fn open_step(&mut self, tab: &str) {
        if !self.can_open(tab) {
            return;
        }
        let script = self.app_registry.find(tab).is_some_and(|app| app.standalone_executable.as_deref() == Some(qnc_ai_open::SCRIPT));
        if script {
            if let Err(error) = qnc_ai_open::go_to_script() {
                self.status = error;
            }
        } else {
            self.activate_tab(tab);
        }
    }

    /// What the forms asked of the desktop since the last frame.
    fn take_asked(&mut self) {
        for asked in qnc_ai_open::asked() {
            self.answer(asked);
        }
    }

    fn answer(&mut self, asked: qnc_ai_open::Asked) {
        match asked {
            qnc_ai_open::Asked::Show(program) => {
                let tab = self.app_registry.entries().iter().find(|app| app.standalone_executable.as_deref() == Some(program.as_str())).map(|app| app.tab_id.clone());
                if let Some(tab) = tab {
                    // The way there may have opened another project.
                    self.reread();
                    self.activate_tab(&tab);
                }
            }
            qnc_ai_open::Asked::Back => {
                // The form left is let go: opened again it starts anew (its header asks again).
                let left = self.active_tab.clone();
                let back = self.before.take().filter(|tab| *tab != left).unwrap_or_else(|| self.roles.project_tab.clone());
                self.activate_tab(&back);
                if self.active_tab != left {
                    self.embedded_apps.remove(&left);
                }
                self.before = None;
            }
            qnc_ai_open::Asked::Failed(error) => self.status = error,
        }
    }

    /// The form shown is done with its step: a project opened goes to the step the role stands on,
    /// any other to the one the role starts with.
    fn consume_navigation(&mut self, source: &AppManifest) -> bool {
        let Some(component) = self.embedded_apps.get_mut(&source.tab_id) else {
            return false;
        };
        if component.take_navigation_request().is_none() {
            return false;
        }
        self.project = qnc_desktop_tabs::read(&self.qnc_root);
        self.started = true;
        let role = &self.roles.roles[self.roles.chosen];
        let next = if source.tab_id == self.roles.project_tab { self.roles.step() } else { role.start.as_deref() };
        if let Some(next) = next.map(str::to_string) {
            self.open_step(&next);
        }
        true
    }

    fn can_activate_in_shell(&self, app: &AppManifest) -> bool {
        match app.host_mode.as_str() {
            "embedded_public_api" => {
                self.embedded_factories.contains_key(&app.desktop_entry)
                    || self.embedded_apps.contains_key(&app.tab_id)
            }
            "external_component" => self.standalone_executable_exists(app),
            _ => false,
        }
    }

    fn standalone_executable_exists(&self, app: &AppManifest) -> bool {
        app.standalone_executable.as_ref().is_some_and(|name| {
            !name.contains(['/', '\\'])
                && self
                    .executable_dir
                    .join(format!("{name}{}", env::consts::EXE_SUFFIX))
                    .is_file()
        })
    }

    /// The surface of the active application in the desktop frame.
    fn body(&mut self, ui: &mut egui::Ui, frame: &mut qnc_board::Frame<'_>) {
        let app = self.app_registry.find(&self.active_tab).cloned();
        if let Some(app) = app {
            if app.host_mode == "embedded_public_api" {
                self.ensure_embedded_component(&app);
                if let Some(component) = self.embedded_apps.get_mut(&app.tab_id) {
                    let ctx = ui.ctx().clone();
                    component.show_in_frame(&ctx, ui, frame);
                    if self.consume_navigation(&app) {
                        ui.ctx().request_repaint();
                    }
                    return;
                }
            }

            qnc_board::show_surface_in_frame(ui, frame, |ui| self.placeholder(ui, &app.label));
            return;
        }

        qnc_board::show_surface_in_frame(ui, frame, |ui| self.placeholder(ui, qnc_ui_text::text("shell.application_registered")));
    }

    fn placeholder(&self, ui: &mut egui::Ui, label: &str) {
        let theme = self.palette();
        let rect = ui.available_rect_before_wrap();
        ui.allocate_exact_size(rect.size(), Sense::hover());
        ui.painter().rect_filled(rect, 0.0, theme.bg);
        ui.allocate_new_ui(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(egui::Layout::top_down(egui::Align::Center)),
            |ui| {
                ui.add_space((rect.height() * 0.42).max(0.0));
                ui.label(
                    RichText::new(label)
                        .size(self.layout.theme_metrics.font_ui)
                        .strong()
                        .color(theme.muted),
                );
            },
        );
    }

    fn footer_status(&self) -> &str {
        self.embedded_apps
            .get(&self.active_tab)
            .and_then(|component| component.footer_status())
            .unwrap_or(&self.status)
    }

    fn close_active_project(&mut self) {
        let result = CloseProjectComponent::from_root(&self.qnc_root).close_active_project();
        match result {
            Ok(outcome) => {
                // Closing the project returns to the project application (user rule
                // 2026-10-01): the bar shows only the first group again.
                self.project = Project::default();
                self.reread();
                let project_tab = self.roles.project_tab.clone();
                self.activate_tab(&project_tab);
                self.status = if outcome.closed {
                    qnc_ui_text::text("shell.active_project_closed").into()
                } else {
                    qnc_ui_text::text("story.msg.no_active_project").into()
                };
            }
            Err(error) => {
                self.status = format!("Close project: {error}");
            }
        }
    }

    /// Reads the project again soon.
    fn reread(&self) {
        if let Some(watch) = &self.watch {
            watch.reread();
        }
    }

    /// The last read of the project (once a second, off this thread). The first one with a project
    /// opens the step to start on; without a project the project application is shown.
    fn refresh_project(&mut self) {
        let root = self.qnc_root.clone();
        let Some(project) = self.watch.get_or_insert_with(|| Watcher::start(root, PROJECT_REREAD)).take() else { return };
        self.follow(project);
    }

    fn follow(&mut self, project: Project) {
        if let Some(error) = &project.error {
            // Not read this time: what is on screen stays, with the name known.
            self.status = error.clone();
            return;
        }
        self.project = project;
        if self.project.name.is_none() {
            self.started = true;
            if self.active_tab != self.roles.project_tab {
                let project_tab = self.roles.project_tab.clone();
                self.activate_tab(&project_tab);
            }
        } else if !std::mem::replace(&mut self.started, true) {
            if let Some(step) = self.roles.step().map(str::to_string) {
                self.open_step(&step);
            }
        }
    }

    fn apply_head(&mut self, intent: HeadIntent) {
        match intent {
            HeadIntent::Role(at) => {
                // Without a project the role is chosen and its steps wait for one.
                if let Some(step) = self.roles.choose(at).map(str::to_string) {
                    self.open_step(&step);
                }
            }
            HeadIntent::Step(tab) => self.open_step(&tab),
            HeadIntent::Project => {
                let project_tab = self.roles.project_tab.clone();
                self.activate_tab(&project_tab);
            }
        }
    }

    /// The shell palette of the chosen theme.
    fn palette(&self) -> Palette {
        qnc_theme_styles::shell_palette(self.theme_id, contract_palette(&self.layout.colors))
    }

    /// What the footer place of the desktop frame shows this frame.
    fn footer(&self) -> FooterBlock {
        FooterBlock {
            style: FooterStyle {
                font_ui: self.layout.theme_metrics.font_ui,
                pad_x: self.layout.theme_metrics.chrome_pad_x,
            },
            palette: self.palette(),
            theme: self.theme_id,
            status: self.footer_status().to_string(),
            link: self.embedded_apps.get(&self.active_tab).and_then(|component| component.footer_link()).map(str::to_string),
            tone: self.embedded_apps.get(&self.active_tab).map(|component| component.footer_tone()).unwrap_or_default(),
            project_open: self.project.name.is_some(),
            intent: None,
        }
    }

    fn apply_footer(&mut self, ctx: &egui::Context, intent: FooterIntent) {
        match intent {
            FooterIntent::CloseProject => self.close_active_project(),
            FooterIntent::OpenLink(file) => {
                if let Err(error) = qnc_status_line::open(&file) {
                    self.status = error;
                }
            }
            FooterIntent::Theme(theme) => {
                self.theme_id = theme;
                apply_visuals(ctx, &self.layout);
                self.status = format!("Tema: {}", theme.label());
            }
        }
    }
}

impl eframe::App for QncShell {
    /// The desktop frame: the board of the active application over the footer, drawn as
    /// one layout tree (user rules 2026-09-30 and 2026-10-01: the footer is a place of
    /// every board; the layout is the frame).
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let started = std::time::Instant::now();
        self.paint_rate.count(ctx, frame, &self.active_tab);
        // Diagnostics: the whole frame of the desktop (the rest of eframe's time is the
        // tessellation and the hand-over to the graphics card).
        qnc_dev_diagnostics::timed_block("desktop-update", || {
            self.draw(ctx);
            // The program on an external screen (laptop + HDMI), after the forms painted.
            self.program_output.show(ctx);
        });
        // A frame of the desktop longer than 25 ms is a moment the hand waits: logged with
        // the application on screen, so a slow piece can be found (diagnostics only).
        let spent = started.elapsed();
        // The blocks of this frame (docs/99 step 5: which block a slow frame spent its time in).
        let blocks = qnc_dev_diagnostics::take_frame_blocks();
        if spent > Duration::from_millis(25) && qnc_dev_diagnostics::player_diagnostics_enabled() {
            qnc_dev_diagnostics::log_line(
                qnc_dev_diagnostics::DiagnosticsStream::Player,
                format!("ui-frame-slow ms={} tab={} blocks=[{blocks}]", spent.as_millis(), self.active_tab),
            );
        }
    }
}

impl QncShell {
    fn draw(&mut self, ctx: &egui::Context) {
        self.take_asked();
        self.refresh_project();
        ctx.request_repaint_after(PROJECT_REREAD);
        let (palette, font) = (self.palette(), self.layout.theme_metrics.font_ui);
        let mut asked = None;
        let roles = &self.roles;
        self.bar.show_with(ctx, |ui, rect| asked = qnc_desktop_head::roles(ui, rect, font, &palette, roles));
        let step = qnc_desktop_head::steps(ctx, font, &palette, &self.roles, &self.project, &self.active_tab, |step| step.tab.as_deref().is_some_and(|tab| self.can_open(tab)));
        if let Some(intent) = asked.or(step) {
            self.apply_head(intent);
        }
        let mut footer = self.footer();
        let mut frame = qnc_board::Frame::desktop(self.layout.shell_metrics.footer_height, &mut footer);
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(self.palette().bg))
            .show(ctx, |ui| self.body(ui, &mut frame));
        drop(frame);
        if let Some(intent) = footer.intent {
            self.apply_footer(ctx, intent);
        }
    }
}

/// The footer place of the desktop frame.
struct FooterBlock {
    style: FooterStyle,
    palette: Palette,
    theme: ThemeId,
    status: String,
    link: Option<String>,
    tone: qnc_status_line::Tone,
    project_open: bool,
    intent: Option<FooterIntent>,
}

impl qnc_board::FrameBlocks for FooterBlock {
    fn block(&mut self, ui: &mut egui::Ui, name: &str, rect: egui::Rect) {
        if name != "footer" {
            return;
        }
        let input = FooterInput { theme: self.theme, status: &self.status, link: self.link.as_deref(), tone: self.tone, project_open: self.project_open };
        self.intent = qnc_shell_footer::show(ui, rect, &self.style, &self.palette, input);
    }
}

pub fn apply_app_fonts(ctx: &egui::Context, shell: &ShellLayoutContract) {
    let mut style = (*ctx.style()).clone();
    let font_ui = shell.theme_metrics.font_ui;
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(font_ui - 1.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(font_ui, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(font_ui, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(20.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(font_ui, FontFamily::Proportional),
    );
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    ctx.set_style(style);
}

pub fn apply_visuals(ctx: &egui::Context, shell: &ShellLayoutContract) {
    let theme = contract_palette(&shell.colors);
    let mut style = (*ctx.style()).clone();
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.visuals.panel_fill = theme.bg;
    style.visuals.window_fill = theme.surface;
    style.visuals.extreme_bg_color = theme.bg;
    style.visuals.faint_bg_color = theme.surface;
    style.visuals.code_bg_color = theme.raised;
    style.visuals.override_text_color = Some(theme.text);
    style.visuals.widgets.noninteractive.bg_fill = theme.surface;
    style.visuals.widgets.noninteractive.weak_bg_fill = theme.raised;
    style.visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, theme.muted);
    style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, theme.border);
    style.visuals.widgets.inactive.bg_fill = theme.raised;
    style.visuals.widgets.inactive.weak_bg_fill = theme.surface;
    style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, theme.text);
    style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, theme.border);
    style.visuals.widgets.hovered.bg_fill = theme.raised;
    style.visuals.widgets.hovered.weak_bg_fill = theme.raised;
    style.visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, theme.text);
    style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, theme.accent);
    style.visuals.widgets.active.bg_fill = theme.accent;
    style.visuals.widgets.active.weak_bg_fill = theme.accent;
    style.visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, Color32::WHITE);
    style.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, theme.accent);
    style.visuals.selection.bg_fill = theme.accent.linear_multiply(0.35);
    style.visuals.selection.stroke = egui::Stroke::new(1.0, theme.focus);
    style.visuals.hyperlink_color = theme.accent;
    // The text cursor in the text colour: egui's light look draws it dark blue, unseen on a dark field.
    style.visuals.text_cursor.stroke = egui::Stroke::new(2.0, theme.text);
    ctx.set_style(style);
}

/// The palette of the shell layout contract (the Dark theme).
fn contract_palette(colors: &ThemeColors) -> Palette {
    Palette {
        bg: qnc_desktop_theme::rgb(colors.bg),
        surface: qnc_desktop_theme::rgb(colors.surface),
        raised: qnc_desktop_theme::rgb(colors.raised),
        border: qnc_desktop_theme::rgb(colors.border),
        text: qnc_desktop_theme::rgb(colors.text),
        muted: qnc_desktop_theme::rgb(colors.muted),
        accent: qnc_desktop_theme::rgb(colors.accent),
        focus: qnc_desktop_theme::rgb(colors.focus),
    }
}

/// The QNC root of the shell (`qnc-dev-diagnostics` holds the one rule).
pub fn resolve_qnc_root() -> Result<PathBuf, String> {
    qnc_dev_diagnostics::resolve_qnc_root().ok_or_else(|| qnc_ui_text::text("shell.root_not_found").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use qnc_ai_open::Asked;
    use qnc_shell_desktop_api::DesktopNavigation;
    use std::{fs, process, time::SystemTime};

    #[test]
    fn loads_embedded_shell_contract() {
        let layout = ShellLayoutContract::load_embedded().expect("shell layout");
        assert_eq!(layout.layout_id, "qnc.ui.shell");
        assert_eq!(
            layout.application_tabs,
            ["project", "ingest", "media_assist", "storyboard"]
        );
    }

    #[test]
    fn project_tab_is_hosted_component() {
        let root = env::temp_dir().join(format!(
            "qnc_shell_component_{}_{}",
            process::id(),
            SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(root.join("contracts").join("ui")).expect("ui dir");
        fs::write(root.join("AGENTS.md"), "").expect("agents");
        fs::write(
            root.join("contracts").join("ui").join("shell.layout.json"),
            "{}",
        )
        .expect("shell");
        let layout = ShellLayoutContract::load_embedded().expect("shell layout");
        let shell = QncShell::new(layout, root.clone(), test_registry(), test_factories(), Roles::load().unwrap());
        assert_eq!(shell.active_tab, "project");
        assert!(shell.embedded_apps.is_empty());
        assert!(shell.embedded_factories.contains_key("qnc_project"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn embedded_component_dispatch_uses_desktop_entry_registry() {
        let root = env::temp_dir().join(format!(
            "qnc_shell_dispatch_{}_{}",
            process::id(),
            SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(root.join("contracts").join("ui")).expect("ui dir");
        fs::write(root.join("AGENTS.md"), "").expect("agents");
        fs::write(
            root.join("contracts").join("ui").join("shell.layout.json"),
            "{}",
        )
        .expect("shell");
        let layout = ShellLayoutContract::load_embedded().expect("shell layout");
        let mut shell = QncShell::new(layout, root.clone(), test_registry(), test_factories(), Roles::load().unwrap());

        shell.activate_tab("project");

        assert!(shell.embedded_apps.contains_key("project"));
        assert!(!shell.status.contains("no registered embedded adapter"));
        let _ = fs::remove_dir_all(root);
    }

    fn test_factories() -> HashMap<String, EmbeddedAppFactory> {
        let project = qnc_project_desktop_adapter::factory();
        HashMap::from([(project.desktop_entry.to_string(), project)])
    }

    fn test_registry() -> AppRegistry {
        AppRegistry {
            entries: vec![AppManifest {
                application_id: "qnc.project".to_string(),
                tab_id: "project".to_string(),
                label: "Project".to_string(),
                enabled: true,
                system: true,
                removable: false,
                priority_group: "a".into(),
                host_mode: "embedded_public_api".to_string(),
                desktop_entry: "qnc_project".to_string(),
                standalone_executable: Some("qnc-project".to_string()),
            }],
        }
    }

    struct NavigationSurface {
        pending: bool,
    }

    impl ShellDesktopApp for NavigationSurface {
        fn show_desktop(&mut self, _: &egui::Context, _: &mut egui::Ui) {}
        fn take_navigation_request(&mut self) -> Option<DesktopNavigation> {
            std::mem::take(&mut self.pending).then_some(DesktopNavigation::NextGroup)
        }
    }

    /// A desktop with the project application and a form for each of `tabs`.
    fn desktop_of(tabs: &[&str]) -> QncShell {
        let root = temp_root("qnc_shell_desktop");
        fs::create_dir_all(&root).unwrap();
        let mut registry = test_registry();
        let mut factories = test_factories();
        for tab in tabs {
            let mut app = registry.entries[0].clone();
            app.application_id = format!("qnc.{tab}");
            app.tab_id = tab.to_string();
            app.desktop_entry = "variant_adapter".into();
            app.standalone_executable = Some(format!("program-{tab}"));
            registry.entries.push(app);
        }
        factories.insert(
            "variant_adapter".into(),
            EmbeddedAppFactory { desktop_entry: "variant_adapter", create: |_| Ok(Box::new(NavigationSurface { pending: false })) },
        );
        let mut shell = QncShell::new(ShellLayoutContract::load_embedded().unwrap(), root, registry, factories, Roles::load().unwrap());
        shell.embedded_apps.insert("project".into(), Box::new(NavigationSurface { pending: true }));
        shell
    }

    fn open_project(shell: &mut QncShell) {
        shell.follow(Project { name: Some("Prilog".into()), error: None });
    }

    #[test]
    fn a_project_opens_the_step_the_role_starts_with_and_none_shows_the_projects() {
        let mut shell = desktop_of(&["media_assist_audio_ai", "storyboard"]);
        shell.follow(Project::default());
        assert_eq!(shell.active_tab, "project");
        shell.apply_head(HeadIntent::Step("storyboard".into()));
        assert_eq!(shell.active_tab, "project", "no step opens without a project");

        let mut shell = desktop_of(&["media_assist_audio_ai", "storyboard"]);
        open_project(&mut shell);
        assert_eq!(shell.active_tab, "media_assist_audio_ai");
        shell.apply_head(HeadIntent::Role(1));
        assert_eq!(shell.active_tab, "storyboard");
        shell.follow(Project { name: None, error: Some("busy".into()) });
        assert_eq!((shell.active_tab.as_str(), shell.status.as_str()), ("storyboard", "busy"), "a read that failed moves nothing");
        shell.follow(Project::default());
        assert_eq!(shell.active_tab, "project");
        fs::remove_dir_all(&shell.qnc_root).unwrap();
    }

    #[test]
    fn a_form_keeps_its_place_when_another_is_shown_and_starts_anew_when_it_is_left() {
        let mut shell = desktop_of(&["media_assist_audio_ai", "storyboard"]);
        open_project(&mut shell);
        shell.answer(Asked::Show("program-storyboard".into()));
        assert_eq!((shell.active_tab.as_str(), shell.roles.chosen), ("storyboard", 1));
        assert!(shell.embedded_apps.contains_key("media_assist_audio_ai"));
        shell.answer(Asked::Back);
        assert_eq!(shell.active_tab, "media_assist_audio_ai");
        assert!(!shell.embedded_apps.contains_key("storyboard"), "left, not hidden");
        fs::remove_dir_all(&shell.qnc_root).unwrap();
    }

    #[test]
    fn a_step_without_its_form_stays_closed() {
        let mut shell = desktop_of(&["media_assist_audio_ai"]);
        open_project(&mut shell);
        assert!(!shell.can_open("storyboard"));
        shell.apply_head(HeadIntent::Role(1));
        assert_eq!(shell.active_tab, "media_assist_audio_ai");
        fs::remove_dir_all(&shell.qnc_root).unwrap();
    }

    struct StatusSurface {
        status: String,
        activations: usize,
    }

    impl ShellDesktopApp for StatusSurface {
        fn show_desktop(&mut self, _: &egui::Context, _: &mut egui::Ui) {}

        fn footer_status(&self) -> Option<&str> {
            Some(&self.status)
        }

        fn on_activated(&mut self) {
            self.activations += 1;
            self.status = format!("Activation {}", self.activations);
        }

        fn on_deactivated(&mut self) {
            self.status = format!("Deactivated after {}", self.activations);
        }
    }

    #[test]
    fn leaving_a_surface_tells_it_to_release_its_player() {
        let mut shell = desktop_of(&["variant"]);
        shell.embedded_apps.insert(
            "variant".into(),
            Box::new(StatusSurface {
                status: String::new(),
                activations: 0,
            }),
        );
        shell.activate_tab("variant");
        shell.activate_tab("variant");
        let status = |shell: &QncShell| {
            shell.embedded_apps["variant"]
                .footer_status()
                .unwrap_or_default()
                .to_string()
        };
        assert_eq!(
            status(&shell),
            "Activation 2",
            "re-selecting the same tab is no switch"
        );
        shell.activate_tab("project");
        assert_eq!(status(&shell), "Deactivated after 2");
        fs::remove_dir_all(shell.qnc_root).unwrap();
    }

    #[test]
    fn footer_uses_only_active_surface_status_without_application_name_switch() {
        let mut shell = desktop_of(&["variant"]);
        shell.embedded_apps.insert(
            "variant".into(),
            Box::new(StatusSurface {
                status: "DB project name".into(),
                activations: 0,
            }),
        );
        shell.status = "Host status".into();
        assert_eq!(shell.footer_status(), "Host status");
        shell.active_tab = "variant".into();
        assert_eq!(shell.footer_status(), "DB project name");
        shell.status = "Theme changed".into();
        assert_eq!(shell.footer_status(), "DB project name");
        shell.activate_tab("project");
        assert_ne!(shell.footer_status(), "DB project name");
        shell.activate_tab("variant");
        assert_eq!(shell.footer_status(), "Activation 1");
        shell.activate_tab("project");
        shell.activate_tab("variant");
        assert_eq!(shell.footer_status(), "Activation 2");
        fs::remove_dir_all(shell.qnc_root).unwrap();
    }

    #[test]
    fn close_active_project_calls_the_public_module_and_returns_to_the_first_group() {
        let mut shell = desktop_of(&["variant"]);
        let data = shell.qnc_root.join("data");
        fs::create_dir_all(&data).unwrap();
        let db = data.join("qnc-projects.db");
        let conn = rusqlite::Connection::open(&db).unwrap();
        conn.execute_batch(
            "
            CREATE TABLE app_settings(key TEXT PRIMARY KEY, value TEXT NOT NULL);
            CREATE VIEW public_app_settings AS SELECT key, value FROM app_settings;
            INSERT INTO app_settings VALUES('active_project_id', 'p1');
            ",
        )
        .unwrap();
        let project_dir = shell.qnc_root.join("projects").join("p1");
        fs::create_dir_all(&project_dir).unwrap();
        fs::write(project_dir.join("project.db"), []).unwrap();
        shell.embedded_apps.insert(
            "variant".into(),
            Box::new(StatusSurface {
                status: "Ingest runtime".into(),
                activations: 0,
            }),
        );
        shell.active_tab = "variant".into();

        shell.close_active_project();

        let active: String = conn
            .query_row(
                "SELECT value FROM app_settings WHERE key='active_project_id'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(active.is_empty());
        assert!(project_dir.join("project.db").is_file());
        assert_eq!(shell.active_tab, "project", "back to the project application");
        assert!(shell.embedded_apps.contains_key("variant"), "no surface is destroyed");
        assert!(shell.project.name.is_none());
        assert_eq!(shell.status, qnc_ui_text::text("shell.active_project_closed"));
        drop(conn);
        fs::remove_dir_all(shell.qnc_root).unwrap();
    }

    fn temp_root(prefix: &str) -> PathBuf {
        env::temp_dir().join(format!(
            "{}_{}_{}",
            prefix,
            process::id(),
            SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0)
        ))
    }
}
