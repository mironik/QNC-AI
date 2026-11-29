//! Which source is a volume and which is not (audit 2026-11-29 B-K2, user: "napraviti kocku za te
//! iznimke"). A registered source is normally a volume: a card or a disk, known again by the serial
//! number of its volume, and a volume without one is refused. Three kinds of source are no volume
//! and have no serial of a volume to be known by:
//!
//! - Incoming (`.../source/incoming`): a folder files arrive in;
//! - the shared folder of a card reader on the network (`.../source/reader-<name>`), while no card
//!   is in it (a card in it is a volume of its own, `volume-<serial>`);
//! - a card base (`.../source/project-<id>`): a folder of this computer whose id is not the serial
//!   of the disk it is on.
//!
//! This block is the one place that says so. Before it, a source without a serial failed the whole
//! list of sources ("source serial_number missing": no browser, no Select, no copy), and a base's
//! id was compared with the serial of its disk ("serial changed"). Pure: no I/O, no state.

/// The id of a source address: what follows `/source/` up to the next `/`.
fn source_id(source_uri: &str) -> Option<&str> {
    let (_, rest) = source_uri.split_once("/source/")?;
    let id = rest.split('/').next().unwrap_or_default();
    (!id.is_empty()).then_some(id)
}

/// Whether the source of `source_uri` is a volume, known again by the serial number of its volume.
/// Incoming, a card reader's shared folder and a card base are not.
pub fn is_volume(source_uri: &str) -> bool {
    !matches!(source_id(source_uri), Some(id) if id == "incoming" || id.starts_with("reader-") || id.starts_with("project-"))
}

/// The serial number the source of `source_uri` is checked against when it is read: the one it was
/// registered with for a volume, none (empty: nothing to check) for a source that is no volume.
/// A volume registered without a serial is refused.
pub fn checked_serial(source_uri: &str, registered: Option<&str>) -> Result<String, &'static str> {
    if !is_volume(source_uri) {
        return Ok(String::new());
    }
    match registered.map(str::trim) {
        Some(serial) if !serial.is_empty() => Ok(serial.to_string()),
        _ => Err("source serial_number missing"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_volume_is_checked_by_its_serial_and_refused_without_one() {
        assert!(is_volume("qnc://local/source/volume-de666c9f"));
        assert_eq!(checked_serial("qnc://local/source/volume-de666c9f", Some("de666c9f")).as_deref(), Ok("de666c9f"));
        assert!(checked_serial("qnc://local/source/volume-de666c9f", None).is_err());
        assert!(checked_serial("qnc://local/source/card", Some("  ")).is_err());
    }

    #[test]
    fn incoming_a_readers_folder_and_a_base_are_no_volumes_and_have_nothing_to_check() {
        for uri in [
            "qnc://local/source/incoming",
            "qnc://lan/server/source/incoming",
            "qnc://lan/192-168-100-28/source/reader-jetson",
            "qnc://local/source/project-ingest_sony_2026-11-24",
        ] {
            assert!(!is_volume(uri), "{uri}");
            assert_eq!(checked_serial(uri, None).as_deref(), Ok(""), "{uri}");
            // The id a base was registered with is not the serial of its disk.
            assert_eq!(checked_serial(uri, Some("ingest_sony_2026-11-24")).as_deref(), Ok(""), "{uri}");
        }
    }

    #[test]
    fn a_file_of_a_source_is_of_its_source() {
        assert!(!is_volume("qnc://local/source/incoming/file/a.mp4"));
        assert!(is_volume("qnc://local/source/volume-de666c9f/file/reader-x/a.mp4"));
    }
}
