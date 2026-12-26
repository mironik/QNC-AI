// A form window: no console of its own (user 2026-11-16: terminals were seen before it).
#![windows_subsystem = "windows"]

const GROUP: &str = "e";

fn main() {
    qnc_dev_diagnostics::log_panics("qnc-media-assist-audio-ai");
    if std::env::args().any(|arg| arg == "--check-contracts") {
        match qnc_editorial_desktop::check_contracts_message(GROUP) {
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

    let root = qnc_editorial_desktop::locate_qnc_root()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    // The form lives inside the desktop (user 2026-12-26); its program only asks for it.
    if let Err(error) = qnc_ai_open::open(&root, "qnc-media-assist-audio-ai") {
        qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("qnc-media-assist-audio-ai not opened: {error}"));
        std::process::exit(1);
    }
}
