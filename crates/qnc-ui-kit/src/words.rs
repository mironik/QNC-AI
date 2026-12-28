//! The words of the interface: what a text is, not how it looks. The sizes and the colours are the style's.

use eframe::egui::{Color32, RichText};

use crate::common::{colour, letters};

/// Plain words of the interface in a colour that says a state (gone, taken, too long).
pub fn words(text: impl Into<String>, ink: Color32) -> RichText {
    RichText::new(text).color(ink).font(letters())
}

/// The title of a window or a dialog.
pub fn title(text: impl Into<String>) -> RichText {
    words(text, colour("text")).font(crate::common::title_letters()).strong()
}

/// The heading of a part of a form, the name of a row.
pub fn heading(text: impl Into<String>) -> RichText {
    words(text, colour("text")).strong()
}

pub fn plain(text: impl Into<String>) -> RichText {
    words(text, colour("text"))
}

/// A label beside a field, a hint, what is said on the side.
pub fn muted(text: impl Into<String>) -> RichText {
    words(text, colour("muted"))
}

/// The second line, a time: quiet, in the same size.
pub fn small(text: impl Into<String>) -> RichText {
    muted(text)
}

pub fn error(text: impl Into<String>) -> RichText {
    words(text, colour("danger"))
}

/// Ready, done, approved.
pub fn done(text: impl Into<String>) -> RichText {
    words(text, colour("done"))
}
