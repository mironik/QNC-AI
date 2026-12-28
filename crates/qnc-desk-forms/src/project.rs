//! Projects and Settings in the desktop: the Project form's own blocks (`qnc-project-desktop`), each a
//! form floating over the one worked in, as large as its style says until the user resizes it.

use std::path::PathBuf;

use eframe::egui;
use qnc_form_look::FormLook;
use qnc_project_desktop::ProjectApp;
use qnc_shell_desktop_api::ShellDesktopApp;

use crate::{log, Form};

/// Draws the app with the margin of a floating form around it.
fn inside(app: &mut ProjectApp, ctx: &egui::Context, ui: &mut egui::Ui) {
    let rect = ui.available_rect_before_wrap().shrink(qnc_style::size("space.wide"));
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| app.show_desktop(ctx, ui, &mut qnc_board::Frame::bare()));
}

fn app(root: &std::path::Path, form: &str) -> Result<ProjectApp, String> {
    let look = FormLook::load(root, form, &["window_width"])?;
    Ok(qnc_project_desktop::create_project_app(root)?.with_look(look, 0.0))
}

/// The projects the user made; one opened goes on in AI Media Assist, a new one starts in Ingest.
pub(crate) struct Projects {
    root: PathBuf,
    app: ProjectApp,
    /// Why a project was not opened.
    error: Option<String>,
}

impl Projects {
    pub(crate) fn make(root: PathBuf) -> Result<Form, String> {
        let mine = qnc_ingest_base::my_stories(&root)?;
        let app = app(&root, "projects")?.projects_only(mine).with_new_label(qnc_wizard_text::text("projects.new"));
        Ok(Box::new(Self { root, app, error: None }))
    }

    /// Ingest on the newest base with no story (made the one Ingest works in), or on its own.
    fn new_project(&self) -> Result<(), String> {
        qnc_guest::may_write()?;
        match qnc_ingest_base::newest_without_story(&self.root)? {
            Some(base) => {
                qnc_ingest_base::open(&self.root, &base.id)?;
                log(format!("ai-projects new project from the base {}", base.name));
            }
            None => log("ai-projects new project: every base has its story, Ingest takes a card or folder".into()),
        }
        qnc_ai_open::open_for_new_story(&self.root, qnc_ai_open::INGEST).map(drop)
    }

    fn open(&self, story: &str) -> Result<(), String> {
        let name = qnc_ingest_base::open_story(&self.root, story)?;
        log(format!("ai-projects opened {name}"));
        qnc_ai_open::open(&self.root, qnc_ai_open::MEDIA_ASSIST).map(drop)
    }
}

impl ShellDesktopApp for Projects {
    fn show_desktop(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        if let Some(error) = &self.error {
            ui.label(qnc_ui_kit::words(error, qnc_desktop_theme::danger()));
        }
        inside(&mut self.app, ctx, ui);
        let done = if self.app.take_new_asked() {
            // The sign-in the desktop asks for is the answer, not an error.
            if qnc_guest::may_change("new project").is_err() && qnc_user_settings::browsing() {
                return;
            }
            self.new_project()
        } else if let Some(story) = self.app.take_opened() {
            self.open(&story)
        } else {
            return;
        };
        if let Err(error) = done {
            log(format!("ai-projects not opened: {error}"));
            self.error = Some(qnc_wizard_text::fill("desk.not_opened", &[("error", &error)]));
        }
    }

    /// As tall as the list is.
    fn panel_size(&self) -> Option<egui::Vec2> {
        let content = self.app.content_height() + 2.0 * qnc_style::size("space.wide");
        Some(egui::vec2(self.app.look()?.get("window_width"), content))
    }

    /// The projects are read again each time the list is shown: another form may have made one.
    fn on_activated(&mut self) {
        self.error = None;
        match qnc_ingest_base::my_stories(&self.root) {
            Ok(mine) => self.app.set_only(mine),
            Err(error) => log(format!("ai-projects the user's stories not read: {error}")),
        }
    }
}

pub(crate) struct Settings(ProjectApp);

impl Settings {
    pub(crate) fn make(root: PathBuf) -> Result<Form, String> {
        // The projects' folder shown is never the bases' folder.
        if let Err(error) = qnc_ingest_base::keep_projects_apart(&root) {
            log(format!("ai-settings projects folder: {error}"));
        }
        Ok(Box::new(Self(app(&root, "settings")?.settings_only())))
    }
}

impl ShellDesktopApp for Settings {
    fn show_desktop(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        inside(&mut self.0, ctx, ui);
    }

    fn panel_size(&self) -> Option<egui::Vec2> {
        let look = self.0.look()?;
        Some(egui::vec2(look.get("window_width"), look.get("window_height")))
    }
}
