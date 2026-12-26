use std::path::PathBuf;

use eframe::egui::{self, CentralPanel, Frame};
use qnc_ingest_application::{action_ids, IngestApplication, IngestIntent, StoryAnswer};

use crate::{
    layout_contract::IngestContracts,
    theme::{self, Theme},
};

pub struct IngestApp {
    contracts: IngestContracts,
    /// The style the contracts were made with.
    styled: u64,
    application: IngestApplication,
    host: qnc_form_host::FormHost,
    root: PathBuf,
}

fn log(line: String) {
    qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, line);
}

/// The Ingest application as the form host sees it.
struct Hosted<'a>(&'a mut IngestApplication);

impl qnc_form_host::FormApplication for Hosted<'_> {
    type Intent = IngestIntent;
    fn has_player(&self) -> bool { self.0.has_player() }
    fn on_player_change(&self, wake: qnc_paint_pace::Wake) { self.0.notify_on_player_change(wake) }
    fn poll(&mut self, pointed: Option<&str>) -> bool { self.0.poll(pointed) }
    fn playing(&self) -> bool { self.0.view().playback.playing() }
    fn next_repaint_delay(&self) -> Option<std::time::Duration> { self.0.next_repaint_delay() }
    fn key_scope(&self) -> Option<&'static str> { self.0.view().focus.key_scope() }
    fn intent_of(event: qnc_action_event::ActionEvent) -> IngestIntent { IngestIntent::empty(event.action_id) }
    fn dispatch(&mut self, intent: IngestIntent) -> bool { self.0.dispatch(intent).request_repaint }
}

impl IngestApp {
    pub fn new(root: PathBuf) -> Result<Self, String> {
        qnc_form_look::about(&["ingest", "ingest_source", "dir_browser", "timeline"]);
        let contracts = IngestContracts::load()?;
        let mut application = IngestApplication::with_store_root(&root)?.with_focus(contracts.focus_names());
        // The form says which orchestrator a card chosen here goes by: the one chosen for the
        // Ingest form in this computer's settings (user 2026-11-16).
        match qnc_ingest_orchestrator::chosen(&root, qnc_ingest_orchestrator::INGEST) {
            Ok(orchestrator) => application = application.with_orchestrator(orchestrator),
            Err(error) => qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("ingest: no orchestrator: {error}")),
        }
        Ok(Self { contracts, styled: qnc_style::version(), application, host: qnc_form_host::FormHost::new(), root })
    }

    pub fn show_desktop(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, frame: &mut qnc_board::Frame<'_>) {
        if self.styled != qnc_style::version() {
            self.styled = qnc_style::version();
            match IngestContracts::load() {
                Ok(contracts) => self.contracts = contracts,
                Err(error) => qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("ingest: style not applied: {error}")),
            }
        }
        // QNC-AI: while the story is asked over the form its keys are the overlay's.
        let over = self.application.story_offer().is_some() || self.application.story_sheet_mut().is_some();
        let scopes: &[&str] = if over { &[] } else { &["ingest"] };
        let theme = Theme::from_contract(&self.contracts.shell);
        let keys = qnc_form_host::FormKeys { catalog: &self.contracts.shortcuts, scopes, play_action: action_ids::PLAY_PAUSE, theme: Some(&theme) };
        self.host.before_paint(ctx, &mut Hosted(&mut self.application), &keys);
        theme::apply(ctx, &theme);
        // The view is borrowed, not copied: it holds every clip and the timeline data.
        if let Some(intent) = qnc_ingest_blocks::render_desktop(ui, frame, &self.contracts, &theme, self.application.view()) {
            qnc_form_host::dispatch(ctx, &mut Hosted(&mut self.application), intent);
        }
        // QNC-AI: Uvezi asks the story over the form (go on or new, then the new project's sheet).
        let offer = self.application.story_offer().map(str::to_string);
        if let Some(chosen) = qnc_story_overlay::show(ctx, &theme, &self.contracts.shortcuts, offer.as_deref(), self.application.story_sheet_mut()) {
            self.application.story_answer(match chosen {
                qnc_story_overlay::Chosen::GoOn => StoryAnswer::GoOn,
                qnc_story_overlay::Chosen::New => StoryAnswer::New,
                qnc_story_overlay::Chosen::Cancel => StoryAnswer::Cancel,
                qnc_story_overlay::Chosen::Sheet(answer) => StoryAnswer::Sheet(answer),
            });
            ctx.request_repaint();
        }
    }

    /// QNC-AI (user 2026-11-12): once the story has the chosen clips, AI Media Assist opens and
    /// Ingest closes.
    fn hand_over(&mut self, ctx: &egui::Context, root: &std::path::Path) {
        if !self.application.take_navigation_request() {
            return;
        }
        match qnc_ai_open::open(root, "qnc-media-assist-audio-ai") {
            Ok(program) => {
                log(format!("ai-ingest handed over to {}", program.display()));
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Err(error) => log(format!("ai-ingest AI Media Assist not opened: {error}")),
        }
    }

    pub fn footer_status(&self) -> &str {
        self.application.footer_status()
    }

    /// The shell shows or hides this surface.
    pub fn set_active(&mut self, active: bool) {
        self.application.set_active(active);
    }

    /// Uvezi has started the import: the shell may open the next application.
    pub fn take_navigation_request(&mut self) -> bool {
        self.application.take_navigation_request()
    }

    pub fn navigation_sequence(&self) -> Result<Vec<qnc_ingest_application::SequenceStep>, String> {
        self.application.navigation_sequence()
    }
}

impl eframe::App for IngestApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let theme = Theme::from_contract(&self.contracts.shell);
        theme::apply(ctx, &theme);
        CentralPanel::default()
            .frame(Frame::NONE.fill(theme.bg))
            .show(ctx, |ui| self.show_desktop(ctx, ui, &mut qnc_board::Frame::bare()));
        let root = self.root.clone();
        self.hand_over(ctx, &root);
    }
}
