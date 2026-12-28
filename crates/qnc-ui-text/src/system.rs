//! The languages the user of the operating system reads, the first one first, as codes (`hr`).

/// Asked of the system once. A test reads no language of its computer.
pub(crate) fn languages() -> Vec<String> {
    static KNOWN: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    if qnc_dev_diagnostics::unit_test() {
        return Vec::new();
    }
    KNOWN.get_or_init(|| read().iter().filter_map(|name| code(name)).collect()).clone()
}

/// `hr` of `hr-HR`, `hr_HR.UTF-8` or `hr`; nothing of `C`.
fn code(name: &str) -> Option<String> {
    let code = name.split(['-', '_', '.', '@']).next()?.to_lowercase();
    (code.len() >= 2 && code.chars().all(|c| c.is_ascii_lowercase()) && code != "posix").then_some(code)
}

#[cfg(windows)]
fn read() -> Vec<String> {
    use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
    let (mut count, mut length) = (0u32, 0u32);
    // The names one after another, each ended by a zero; the first call says how long they are.
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, std::ptr::null_mut(), &mut length) } == 0 {
        return Vec::new();
    }
    let mut names = vec![0u16; length as usize];
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, names.as_mut_ptr(), &mut length) } == 0 {
        return Vec::new();
    }
    names.split(|unit| *unit == 0).filter(|name| !name.is_empty()).map(String::from_utf16_lossy).collect()
}

#[cfg(not(windows))]
fn read() -> Vec<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|key| std::env::var(key).ok()).filter(|name| !name.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_name_of_the_system_gives_its_language() {
        let code = |name| super::code(name);
        assert_eq!((code("hr-HR").as_deref(), code("de_AT.UTF-8").as_deref(), code("sr-Latn-RS").as_deref()), (Some("hr"), Some("de"), Some("sr")));
        assert_eq!((code("C"), code("POSIX"), code("")), (None, None, None));
        #[cfg(windows)]
        assert!(super::read().iter().any(|name| super::code(name).is_some()), "the system names a language");
    }
}
