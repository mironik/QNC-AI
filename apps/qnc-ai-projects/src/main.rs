//! QNC-AI Projects: asks the desktop for the list of the stories the user made. The form lives inside the desktop
//! (user 2026-12-26: "desktop nema smisla ako se forme otvaraju izvan desktopa"); this program is
//! what the tray and a shortcut start.

#![windows_subsystem = "windows"]

fn main() {
    qnc_dev_diagnostics::log_panics("qnc-ai-projects");
    let root = qnc_dev_diagnostics::resolve_qnc_root().unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    if let Err(error) = qnc_ai_open::open(&root, qnc_ai_open::PROJECTS) {
        qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("ai-projects not opened: {error}"));
        std::process::exit(1);
    }
}
