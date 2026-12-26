use eframe::egui;
use qnc_project_blocks::{layout_contract::AppContracts, theme::Theme};
use qnc_project_session::ProjectSession;

/// Project on the desktop board: the contracts, the session and its blocks. The form
/// only passes what the blocks ask for to the session.
pub struct ProjectApp {
    contracts: AppContracts,
    session: ProjectSession,
    /// QNC-AI: only the settings (the Settings form the tray opens).
    settings_only: bool,
    /// QNC-AI: only the project list (the Projects form); the project a row opens.
    projects_only: bool,
    opened: Option<String>,
    /// QNC-AI Projects: the label of the new-project row, a new project asked for, the content height.
    new_label: String,
    new_asked: bool,
    height: f32,
    /// The form's look (user 2026-11-16: the look editor of every form), the values the contracts
    /// were last made with, and the height the window adds above the content (its title bar).
    look: Option<qnc_form_look::FormLook>,
    look_stamp: u64,
    look_extra: f32,
}

impl ProjectApp {
    pub(crate) fn new(contracts: AppContracts, session: ProjectSession) -> Self {
        Self { contracts, session, settings_only: false, projects_only: false, opened: None, new_label: String::new(), new_asked: false, height: 0.0, look: None, look_stamp: 0, look_extra: 0.0 }
    }

    /// QNC-AI: the project list on its own, only the projects `only`; a row opened is not opened
    /// here but given by [`Self::take_opened`].
    pub fn projects_only(mut self, only: std::collections::BTreeSet<String>) -> Self {
        self.projects_only = true;
        self.session.only = Some(only);
        self
    }

    /// The projects the list shows, read again (the form is shown again in the desktop).
    pub fn set_only(&mut self, only: std::collections::BTreeSet<String>) {
        self.session.only = Some(only);
        self.session.refresh_projects();
    }

    /// The id of the project a row of the Projects form opened.
    pub fn take_opened(&mut self) -> Option<String> {
        self.opened.take()
    }

    /// QNC-AI Projects: the label of the row after the projects that makes a new one.
    pub fn with_new_label(mut self, label: String) -> Self {
        self.new_label = label;
        self
    }

    /// Was the new-project row clicked since the last call.
    pub fn take_new_asked(&mut self) -> bool {
        std::mem::take(&mut self.new_asked)
    }

    /// How tall the Projects content was last drawn (the window is sized to it).
    pub fn content_height(&self) -> f32 {
        self.height
    }

    /// The form's look: its editor (the hidden button before the title), its measures put into
    /// the project layout, and the window's size when the look has one (`extra`: what the window
    /// adds above the content).
    pub fn with_look(mut self, look: qnc_form_look::FormLook, extra: f32) -> Self {
        (self.look, self.look_extra) = (Some(look), extra);
        self
    }

    /// The form's look, when it has one.
    pub fn look(&self) -> Option<&qnc_form_look::FormLook> {
        self.look.as_ref()
    }

    /// QNC-AI: the settings on their own, their advanced part open.
    pub fn settings_only(mut self) -> Self {
        self.settings_only = true;
        self.session.advanced_open = true;
        self
    }

    pub fn footer_status(&self) -> &str {
        self.session.footer_status()
    }

    pub fn take_navigation_trigger(&mut self) -> bool {
        self.session.take_navigation_trigger()
    }

    pub fn navigation_sequence(
        &self,
    ) -> Result<Vec<qnc_project_application::ProjectNavigationStep>, String> {
        self.session.navigation_sequence()
    }

    /// Takes the style anew when it changed.
    fn restyle(&mut self, ctx: &egui::Context) {
        let Some(look) = self.look.as_ref().filter(|_| self.look_stamp != qnc_style::version()) else { return };
        self.look_stamp = qnc_style::version();
        let contracts = AppContracts::load_embedded().map(|contracts| qnc_project_blocks::apply_style(ctx, &contracts)).and_then(|()| AppContracts::load_with(Some(look)));
        match contracts {
            Ok(contracts) => self.contracts = contracts,
            Err(error) => qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("project style not applied: {error}")),
        }
    }

    pub fn show_desktop(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, frame: &mut qnc_board::Frame<'_>) {
        self.restyle(ctx);
        // The registry works in the background: its replies are taken here.
        if self.session.component.applications.poll() | self.session.poll() || self.session.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(20));
        }
        if self.projects_only {
            let (intents, alone) = qnc_project_blocks::show_projects(ctx, ui, &self.contracts, &mut self.session, &self.new_label);
            self.new_asked |= alone.new_asked;
            self.height = alone.height;
            for intent in intents {
                let row = match intent {
                    qnc_project_session::ProjectIntent::OpenProjectRow { index } => Some(index),
                    qnc_project_session::ProjectIntent::OpenSelectedProject => self.session.selected_project,
                    intent => {
                        self.session.dispatch(intent);
                        None
                    }
                };
                if let Some(project) = row.and_then(|index| self.session.projects.get(index)) {
                    self.opened = Some(project.project_id.clone());
                }
            }
            return;
        }
        let intents = if self.settings_only {
            qnc_settings_board::show_settings(ui, &self.contracts, &mut self.session)
        } else {
            qnc_project_blocks::show(ctx, ui, frame, &self.contracts, &mut self.session)
        };
        for intent in intents {
            self.session.dispatch(intent);
        }
    }
}

impl eframe::App for ProjectApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(look) = self.look.as_ref().filter(|look| look.has("window_height")) {
            look.window(ctx, self.look_extra);
        }
        self.restyle(ctx);
        let t = Theme::from_contract(&self.contracts.shell.colors);
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(t.bg))
            .show(ctx, |ui| self.show_desktop(ctx, ui, &mut qnc_board::Frame::bare()));
    }
}
