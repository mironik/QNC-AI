//! The ingest of a card or a folder without a window (user 2026-12-01: no form does any work; the
//! Wizard's window is only what shows it). The tray starts it beside the window, pinned to the
//! card's base (`QNC_WORK_PROJECT`): `--card <serial>` the one card, `--folder-uri <uri>` a folder
//! (`--folder-label <text>` as the user saw it), `--goes-on` a kept base going on. One runs per
//! base and source. The work itself is the block `qnc-card-ingest`.

#![windows_subsystem = "windows"]

fn log(line: String) {
    qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, line);
}

fn main() {
    qnc_dev_diagnostics::log_panics("qnc-card-ingest-run");
    let arg = |name: &str| std::env::args().skip_while(|arg| arg != name).nth(1);
    let ask = qnc_card_ingest::RunAsk { card: arg("--card"), folder_uri: arg("--folder-uri"), folder_label: arg("--folder-label"), goes_on: std::env::args().any(|arg| arg == "--goes-on") };
    let base = qnc_work_settings::pinned_project().unwrap_or_default();
    if base.is_empty() || (ask.card.is_none() && ask.folder_uri.is_none()) {
        return log(format!("card-ingest-run not started: base={base:?} {ask:?}"));
    }
    let source = if ask.folder_uri.is_some() { "folder" } else { "card" };
    let Ok(Some(_one)) = qnc_tray::OneCopy::take(&format!("QNC-AI-card-ingest-run-{base}-{source}")) else {
        return log(format!("card-ingest-run of {base} ({source}) runs already"));
    };
    let Some(root) = qnc_dev_diagnostics::resolve_qnc_root() else {
        return log("card-ingest-run not started: no QNC root".into());
    };
    let cancel = qnc_tray::Signal::listen(&qnc_card_ingest::cancel_signal(&base)).map_err(|error| log(format!("card-ingest-run cancel signal: {error}"))).ok();
    log(format!("card-ingest-run base={base} {ask:?}"));
    let ready = qnc_card_ingest::ready_signal(&base);
    if let Err(error) = qnc_card_ingest::run(&root, &base, &ask, &|| cancel.as_ref().is_some_and(qnc_tray::Signal::fired), &|| _ = qnc_tray::Signal::fire(&ready)) {
        log(format!("card-ingest-run of {base} failed: {error}"));
    }
}
