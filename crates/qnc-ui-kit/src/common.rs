//! What every resource is drawn from (user 2026-12-27: "svi resursi zasnivani na zajednickom stilu"): the
//! colours, the lines, the corners and the letters of the one style. No resource has one of its own.

use eframe::egui::{Color32, CornerRadius, FontId, Stroke};

pub(crate) fn colour(name: &str) -> Color32 {
    let [r, g, b] = qnc_style::colour(&format!("colors.{name}"));
    Color32::from_rgb(r, g, b)
}

pub(crate) fn thin(name: &str) -> Stroke {
    Stroke::new(qnc_style::size("line.thin"), colour(name))
}

pub(crate) fn strong(name: &str) -> Stroke {
    Stroke::new(qnc_style::size("line.strong"), colour(name))
}

/// The corner of what is pressed or written in.
pub(crate) fn control_corner() -> CornerRadius {
    CornerRadius::same(qnc_style::size("corner.control") as u8)
}

/// The corner of what lies over the desktop.
pub(crate) fn window_corner() -> CornerRadius {
    CornerRadius::same(qnc_style::size("corner.window") as u8)
}

/// The letters of every text that is not a title: one size, never under the one of the system (user 2026-12-28:
/// "ne smijes imati nista manje od sistemskog fonta").
pub(crate) fn letters() -> FontId {
    FontId::proportional(qnc_style::size("controls.font_ui"))
}

/// The letters of the header of a window: larger than the menu under it (user 2026-12-28: "upisi u stil", 20).
pub(crate) fn header_letters() -> FontId {
    FontId::proportional(qnc_style::size("title_bar.font"))
}

/// The letters of the menu: a little larger than the text (user 2026-12-28:
/// "izbornik je uvijek veci od teksta").
pub(crate) fn menu_letters() -> FontId {
    FontId::proportional(qnc_style::size("navigation.font"))
}

/// The letters of the title of a window or a dialog: larger than the text.
pub(crate) fn title_letters() -> FontId {
    FontId::proportional(letters().size + qnc_style::size("dialog.title_larger"))
}

/// The same size with every sign equally wide, for a time code.
pub(crate) fn digits() -> FontId {
    FontId::monospace(letters().size)
}

/// The light over what is under the pointer or pressed.
pub(crate) fn lit(state: &str) -> Color32 {
    Color32::from_white_alpha(qnc_style::size(&format!("state.{state}")) as u8)
}

/// A colour laid over what is under it (four numbers in the style).
pub(crate) fn veil(name: &str) -> Color32 {
    ink_of(&qnc_style::part(&format!("colors.{name}")))
}

/// The colour of a list of numbers of the style.
pub(crate) fn ink_of(numbers: &serde_json::Value) -> Color32 {
    let number = |at: usize, none: u8| numbers.get(at).and_then(|number| number.as_u64()).map_or(none, |number| number as u8);
    Color32::from_rgba_unmultiplied(number(0, 0), number(1, 0), number(2, 0), number(3, 255))
}

#[cfg(test)]
mod tests {
    /// One size of text: no resource takes a size of its own; the header, the menu and a title have theirs (`header_letters`, `menu_letters`, `title_letters`).
    #[test]
    fn every_text_of_the_resources_takes_its_letters_from_one_place() {
        for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap().flatten() {
            if file.file_name() == "common.rs" {
                continue;
            }
            let text = std::fs::read_to_string(file.path()).unwrap();
            for line in text.split("#[cfg(test)]").next().unwrap().lines() {
                let own = ["FontId::proportional(", "FontId::monospace(", "FontId::new("].iter().any(|font| line.contains(font));
                assert!(!own, "{:?}: {line}", file.file_name());
            }
        }
    }
}
