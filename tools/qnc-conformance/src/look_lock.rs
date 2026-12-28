//! The lock of the look (user 2026-12-27: "zakljucaj stil i resurse"): the style and the shared resources
//! are as the user saw and locked them. Every change of them, a new file and a missing one are an error
//! until the user unlocks. The lock is `look-lock.json`; this program prints a new one, it never writes it.

use std::{collections::BTreeMap, fs, path::Path};

use qnc_contracts::ValidationReport;

pub const LOCK: &str = "tools/qnc-conformance/look-lock.json";
const STYLE: &str = "style/qnc.style.json";
/// The resources and what reads a board file with them.
const RESOURCES: [&str; 2] = ["crates/qnc-ui-kit/src", "crates/qnc-ui-board/src"];

/// The print of a file: the same on every system, whatever its line ends (FNV-1a).
fn print_of(bytes: &[u8]) -> String {
    let hash = bytes.iter().filter(|byte| **byte != b'\r').fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3));
    format!("{hash:016x}")
}

/// Every locked file with its print, as it is now.
pub fn current(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut files = vec![STYLE.to_string()];
    for folder in RESOURCES {
        let entries = fs::read_dir(root.join(folder)).map_err(|error| format!("{folder}: {error}"))?;
        for entry in entries {
            let name = entry.map_err(|error| format!("{folder}: {error}"))?.file_name().to_string_lossy().into_owned();
            files.push(format!("{folder}/{name}"));
        }
    }
    files.into_iter().map(|file| fs::read(root.join(&file)).map(|bytes| (file.clone(), print_of(&bytes))).map_err(|error| format!("{file}: {error}"))).collect()
}

pub fn check(root: &Path) -> ValidationReport {
    let mut report = ValidationReport::new();
    let locked = fs::read_to_string(root.join(LOCK)).map_err(|error| format!("{LOCK}: {error}")).and_then(|text| serde_json::from_str::<BTreeMap<String, String>>(&text).map_err(|error| format!("{LOCK}: {error}")));
    match (locked, current(root)) {
        (Ok(locked), Ok(now)) => differences(&locked, &now).into_iter().for_each(|difference| report.error(difference)),
        (locked, now) => [locked.err(), now.err()].into_iter().flatten().for_each(|error| report.error(error)),
    }
    report
}

fn differences(locked: &BTreeMap<String, String>, now: &BTreeMap<String, String>) -> Vec<String> {
    let changed = now.iter().filter_map(|(file, print)| match locked.get(file) {
        None => Some(format!("{file}: added, but the style and the resources are locked")),
        Some(was) if was != print => Some(format!("{file}: changed, but the style and the resources are locked")),
        Some(_) => None,
    });
    let gone = locked.keys().filter(|file| !now.contains_key(*file)).map(|file| format!("{file}: gone, but the style and the resources are locked"));
    changed.chain(gone).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_an_added_and_a_missing_file_are_told_and_line_ends_are_not_a_change() {
        let all = |files: &[(&str, &str)]| files.iter().map(|(file, text)| (file.to_string(), print_of(text.as_bytes()))).collect::<BTreeMap<_, _>>();
        let locked = all(&[("a", "one\n"), ("b", "two\n"), ("c", "three\n")]);
        assert!(differences(&locked, &all(&[("a", "one\r\n"), ("b", "two\n"), ("c", "three\n")])).is_empty());
        let told = differences(&locked, &all(&[("a", "one\n"), ("b", "2\n"), ("d", "four\n")]));
        assert_eq!(told.len(), 3);
        assert!(told[0].starts_with("b: changed") && told[1].starts_with("d: added") && told[2].starts_with("c: gone"));
    }
}
