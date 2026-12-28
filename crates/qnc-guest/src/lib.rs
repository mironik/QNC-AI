//! The guest only reads (user 2026-12-26: "uvedi korisnika Gost.. on moze samo citati, i nista
//! vise"). Every block that writes the registry, a project, a catalog or a file of a project asks here
//! first, so a write is refused where it is made, whatever button, key or form asked for it. An
//! export is the exception (user 2026-12-26: "gostu bi omogucio export xml i export"): a program of
//! its own that writes the finished file. Who the guest is is kept by `qnc-user-settings`.

use std::sync::atomic::{AtomicBool, Ordering};

pub const MODULE_ID: &str = "qnc.module.guest";

/// The user wanted to write something while nobody is signed in; the desktop asks who works here.
static CHANGE_ASKED: AtomicBool = AtomicBool::new(false);

/// [`may_write`] for what the user does themselves (user 2026-12-27: "prijava samo ako nesto hoce
/// raditi"): refused while nobody is signed in, it has the desktop ask for the sign-in. What the program
/// writes on its own asks [`may_write`] and never brings it up. `what` is told in the log.
pub fn may_change(what: &str) -> Result<(), String> {
    if qnc_user_settings::browsing() {
        qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("sign-in asked by {what}"));
        CHANGE_ASKED.store(true, Ordering::SeqCst);
    }
    may_write()
}

/// Whether the user wanted to write something since the last look.
pub fn change_asked() -> bool {
    CHANGE_ASKED.swap(false, Ordering::SeqCst)
}

/// Whether the guest sits at this program.
pub fn here() -> bool {
    qnc_user_settings::guest()
}

/// The refusal, in the user's language, when the guest sits at this program.
pub fn may_write() -> Result<(), String> {
    if here() {
        return Err(qnc_ui_text::text("users.guest_reads").to_string());
    }
    Ok(())
}
