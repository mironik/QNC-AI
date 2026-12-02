//! The disks attached to this computer now, with their volume serial number (user
//! 2026-10-16: a USB disk or card the system sees is a source without being added by
//! hand). Read only: it lists, it never mounts, writes or scans.
//!
//! Windows: every drive letter with a file system and its volume serial. Other systems
//! do not expose a volume serial the same way; there the list is empty for now and the
//! host configuration names the sources.

use std::path::PathBuf;

pub const MODULE_ID: &str = "qnc.module.source-volumes";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// An attached disk: its root, its volume serial (8 hex digits) and its label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Volume {
    pub root: PathBuf,
    pub serial_number: String,
    pub volume_name: Option<String>,
}

impl Volume {
    /// The QNC source URI of the disk: one per volume serial, whatever letter it got.
    pub fn source_uri(&self) -> String {
        format!("qnc://local/source/volume-{}", self.serial_number)
    }
}

/// What kind of disk a volume is, as the system says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskKind {
    /// A card in a reader, a USB stick (the system calls them removable).
    Removable,
    /// A disk built in or a USB disk the system calls fixed.
    Fixed,
    Network,
    Optical,
    Other,
}

/// What tells two disks apart besides their serial: their kind and size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Description {
    pub kind: DiskKind,
    pub size_bytes: Option<u64>,
}

/// The kind and size of the disk at `root` (read only; nothing is mounted).
pub fn describe(root: &std::path::Path) -> Description {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW};
        let wide: Vec<u16> = root.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        // SAFETY: the path is a zero-terminated wide string living through the calls.
        let kind = match unsafe { GetDriveTypeW(wide.as_ptr()) } {
            2 => DiskKind::Removable,
            3 => DiskKind::Fixed,
            4 => DiskKind::Network,
            5 => DiskKind::Optical,
            _ => DiskKind::Other,
        };
        let mut total = 0u64;
        // SAFETY: as above; the output lives through the call.
        let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), std::ptr::null_mut(), &mut total, std::ptr::null_mut()) };
        Description { kind, size_bytes: (ok != 0 && total > 0).then_some(total) }
    }
    #[cfg(not(windows))]
    {
        let _ = root;
        Description { kind: DiskKind::Other, size_bytes: None }
    }
}

/// The disks attached now. A drive letter mapped to a share of the network is never waited for
/// (user 2026-12-02: the tray stood 21 s at its start on `U:` mapped to a reader that did not
/// answer, and the form asked of its menu opened only then): each is read by a thread of its own,
/// again every [`NETWORK_EVERY`], and this gives what it last found; one asked for the first time
/// is given [`NETWORK_FIRST_WAIT`] to answer.
pub fn mounted() -> Vec<Volume> {
    #[cfg(windows)]
    {
        (b'A'..=b'Z')
            .filter_map(|letter| {
                let root = PathBuf::from(format!("{}:\\", letter as char));
                match describe_kind(&root) {
                    DiskKind::Network => network::latest(letter, root),
                    _ => read(root),
                }
            })
            .collect()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// How often a drive mapped to the network is read again.
pub const NETWORK_EVERY: std::time::Duration = std::time::Duration::from_secs(2);
/// How long a drive mapped to the network, asked for the first time, is given to answer.
pub const NETWORK_FIRST_WAIT: std::time::Duration = std::time::Duration::from_millis(300);

/// The volume at a drive's root, when a disk is there.
#[cfg(windows)]
fn read(root: PathBuf) -> Option<Volume> {
    if !root.is_dir() {
        return None;
    }
    let (serial_number, volume_name) = identity(&root)?;
    Some(Volume { root, serial_number, volume_name })
}

/// The kind of drive at a root as the system holds it (no disk or network is touched).
#[cfg(windows)]
fn describe_kind(root: &std::path::Path) -> DiskKind {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = root.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    // SAFETY: the path is a zero-terminated wide string living through the call.
    match unsafe { windows_sys::Win32::Storage::FileSystem::GetDriveTypeW(wide.as_ptr()) } {
        2 => DiskKind::Removable,
        3 => DiskKind::Fixed,
        4 => DiskKind::Network,
        5 => DiskKind::Optical,
        _ => DiskKind::Other,
    }
}

/// The drives mapped to the network: each read by its own thread, so a share that does not answer
/// holds nobody.
#[cfg(windows)]
mod network {
    use super::{describe_kind, read, DiskKind, Volume, NETWORK_EVERY, NETWORK_FIRST_WAIT};
    use std::{
        collections::BTreeMap,
        path::PathBuf,
        sync::{Arc, Mutex, OnceLock},
    };

    /// What the thread of a drive last found: nothing yet, or its volume (none while it is away).
    type Found = Arc<Mutex<Option<Option<Volume>>>>;

    fn drives() -> &'static Mutex<BTreeMap<u8, Found>> {
        static DRIVES: OnceLock<Mutex<BTreeMap<u8, Found>>> = OnceLock::new();
        DRIVES.get_or_init(Default::default)
    }

    pub fn latest(letter: u8, root: PathBuf) -> Option<Volume> {
        let (found, new) = {
            let mut drives = drives().lock().ok()?;
            match drives.get(&letter) {
                Some(found) => (found.clone(), false),
                None => {
                    let found = Found::default();
                    drives.insert(letter, found.clone());
                    (found, true)
                }
            }
        };
        if new {
            let shared = found.clone();
            let spawned = std::thread::Builder::new().name(format!("qnc-network-drive-{}", letter as char)).spawn(move || {
                // Read while the letter is a network drive; unmapped, the next ask starts anew.
                while describe_kind(&root) == DiskKind::Network {
                    let volume = read(root.clone());
                    if let Ok(mut latest) = shared.lock() {
                        *latest = Some(volume);
                    }
                    std::thread::sleep(NETWORK_EVERY);
                }
                if let Ok(mut drives) = drives().lock() {
                    drives.remove(&letter);
                }
            });
            if spawned.is_err() {
                if let Ok(mut drives) = drives().lock() {
                    drives.remove(&letter);
                }
                return None;
            }
            let since = std::time::Instant::now();
            while since.elapsed() < NETWORK_FIRST_WAIT && found.lock().map(|found| found.is_none()).unwrap_or(false) {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
        found.lock().ok().and_then(|found| found.clone().flatten())
    }
}

#[cfg(windows)]
fn identity(root: &std::path::Path) -> Option<(String, Option<String>)> {
    use std::{os::windows::ffi::OsStrExt, ptr::null_mut};
    use windows_sys::Win32::Storage::FileSystem::GetVolumeInformationW;
    let wide: Vec<u16> = root.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let mut name = vec![0u16; 260];
    let mut serial = 0u32;
    // SAFETY: the buffers live through the call and their lengths are given.
    let ok = unsafe {
        GetVolumeInformationW(wide.as_ptr(), name.as_mut_ptr(), name.len() as u32, &mut serial, null_mut(), null_mut(), null_mut(), 0)
    };
    if ok == 0 {
        return None;
    }
    let end = name.iter().position(|value| *value == 0).unwrap_or(name.len());
    let label = String::from_utf16_lossy(&name[..end]);
    Some((format!("{serial:08x}"), (!label.trim().is_empty()).then_some(label)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disk_is_a_source_by_its_serial() {
        let volume = Volume { root: PathBuf::from("E:\\"), serial_number: "7e80f1fb".into(), volume_name: None };
        assert_eq!(volume.source_uri(), "qnc://local/source/volume-7e80f1fb");
    }

    #[cfg(windows)]
    #[test]
    fn the_system_disk_is_listed_with_its_serial() {
        let volumes = mounted();
        assert!(volumes.iter().any(|volume| volume.root.to_string_lossy().starts_with("C:") && volume.serial_number.len() == 8));
    }

    /// Whatever drives are mapped to the network on this computer, answering or not.
    #[cfg(windows)]
    #[test]
    fn listing_the_disks_never_waits_for_the_network() {
        let since = std::time::Instant::now();
        let _ = mounted();
        assert!(since.elapsed() < NETWORK_FIRST_WAIT * 26 + std::time::Duration::from_secs(1), "{:?}", since.elapsed());
        let since = std::time::Instant::now();
        let _ = mounted();
        assert!(since.elapsed() < std::time::Duration::from_secs(1), "the second listing waits for nothing: {:?}", since.elapsed());
    }

    #[cfg(windows)]
    #[test]
    fn the_system_disk_is_fixed_and_has_a_size() {
        let description = describe(std::path::Path::new("C:\\"));
        assert_eq!(description.kind, DiskKind::Fixed);
        assert!(description.size_bytes.is_some_and(|bytes| bytes > 1 << 30));
    }
}
