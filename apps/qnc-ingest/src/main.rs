// A form window: no console of its own (user 2026-11-16: terminals were seen before it).
#![windows_subsystem = "windows"]

use std::env;

fn main() {
    qnc_dev_diagnostics::log_panics("qnc-ingest");
    if env::args().any(|arg| arg == "--check-contracts") {
        match qnc_ingest_desktop::check_contracts_message() {
            Ok(message) => {
                println!("{message}");
                return;
            }
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(2);
            }
        }
    }

    // The one root rule (`qnc-dev-diagnostics`): never the working directory by default.
    let qnc_root = qnc_dev_diagnostics::resolve_qnc_root().unwrap_or_else(|| {
        eprintln!("{}", qnc_ui_text::text("shell.root_not_found"));
        std::process::exit(2);
    });
    // The form lives inside the desktop (user 2026-12-26); its program only asks for it.
    if let Err(error) = qnc_ai_open::open(&qnc_root, qnc_ai_open::INGEST) {
        qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("qnc-ingest not opened: {error}"));
        std::process::exit(1);
    }
}
