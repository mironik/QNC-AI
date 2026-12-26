//! The style (`qnc-style`) as the system's own drawing takes it: the tray's menu and its notices.

pub(crate) type Rgb = (u8, u8, u8);

pub(crate) fn colour(name: &str) -> Rgb {
    let [r, g, b] = qnc_style::colour(&format!("colors.{name}"));
    (r, g, b)
}

/// A size of the tray, in whole points.
pub(crate) fn size(name: &str) -> i32 {
    qnc_style::size(&format!("tray.{name}")).round() as i32
}
