//! The words of the QNC user interface (user decision 2026-10-14: everything in English, every text
//! with a code, so the language can be chosen; user 2026-12-26: the interface is multilingual, more
//! languages can be added). A language is the folder `languages/<code>` of the QNC root: every `.json`
//! in it holds texts by code, one of them the language's own `name`. The folder is read when the
//! program starts, so a new language or a corrected word needs no build; the copy the program was
//! built with stands where the root has no file. A text a language lacks is the English one. The
//! layout contracts write a text as `@code`. The language is a setting of the user signed in
//! (`ui-language.json`, `{"language": "en"}`, else the computer's; `qnc-user-settings`). A code English
//! lacks is an error, never a made-up text. It reads no project database and knows no application.

mod system;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};

use serde_json::Value;

pub const MODULE_ID: &str = "qnc.module.ui-text";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The language every other dictionary follows.
pub const BASE_LANGUAGE: &str = "en";

/// The folder of the languages in the QNC root.
pub const FOLDER: &str = "languages";

/// The dictionaries QNC is built with: language code and its files.
pub const DICTIONARIES: &[(&str, &[&str])] = include!(concat!(env!("OUT_DIR"), "/languages.rs"));

/// The texts of one language.
#[derive(Debug, Clone)]
pub struct Texts {
    pub language: String,
    /// The language's own name.
    pub name: String,
    texts: BTreeMap<String, String>,
}

impl Texts {
    /// The dictionary of `language` as built, only its own texts.
    pub fn for_language(language: &str) -> Result<Self, String> {
        Self::of(None, language)
    }

    /// The dictionary of `language`: the files of `root` over the built ones.
    fn of(root: Option<&Path>, language: &str) -> Result<Self, String> {
        let built = DICTIONARIES.iter().find(|(code, _)| *code == language).map(|(_, parts)| parts.iter().map(|json| json.to_string()).collect::<Vec<_>>());
        let own = files(root, language);
        if built.is_none() && own.is_empty() {
            return Err(format!("QNC nema rjecnik za jezik '{language}'."));
        }
        let mut read = Self { language: language.into(), name: String::new(), texts: BTreeMap::new() };
        for json in built.iter().flatten() {
            read.take(json, false).map_err(|error| format!("rjecnik '{language}': {error}"))?;
        }
        for path in own {
            // A file that cannot be read takes nothing away from the others.
            if let Err(error) = std::fs::read_to_string(&path).map_err(|error| error.to_string()).and_then(|json| read.take(&json, true)) {
                log(&format!("{}: {error}", path.display()));
            }
        }
        if read.texts.is_empty() {
            return Err(format!("rjecnik '{language}' nema tekstova"));
        }
        Ok(read)
    }

    /// The texts of one file; a code said twice in the built files is an error, a file of the root says it anew.
    fn take(&mut self, json: &str, anew: bool) -> Result<(), String> {
        // A text editor may write the mark of UTF-8 first.
        let file: Dictionary = serde_json::from_str(json.trim_start_matches('\u{feff}')).map_err(|error| error.to_string())?;
        if file.language != self.language {
            return Err(format!("oznacen je kao '{}'", file.language));
        }
        if !file.name.is_empty() {
            self.name = file.name;
        }
        for (code, text) in file.texts {
            if self.texts.insert(code.clone(), text).is_some() && !anew {
                return Err(format!("ima '{code}' dvaput"));
            }
        }
        Ok(())
    }

    /// The language the user chose (`ui-language.json` in the user's settings, else the computer's),
    /// else the base one; the English text stands for one it lacks.
    pub fn for_host(root: Option<&Path>) -> Result<Self, String> {
        let language = root.map_or_else(|| BASE_LANGUAGE.to_string(), chosen_language);
        Self::in_language(root, &language).or_else(|error| {
            log(&error);
            Self::of(root, BASE_LANGUAGE)
        })
    }

    /// `language`, the English text standing for one it lacks.
    fn in_language(root: Option<&Path>, language: &str) -> Result<Self, String> {
        let mut chosen = Self::of(root, language)?;
        if language == BASE_LANGUAGE {
            return Ok(chosen);
        }
        let lacks: Vec<_> = Self::of(root, BASE_LANGUAGE)?.texts.into_iter().filter(|(code, _)| !chosen.texts.contains_key(code)).collect();
        if let Some((code, _)) = lacks.first() {
            log(&format!("'{language}' nema {} tekstova (prvi '{code}'), na engleskom su", lacks.len()));
        }
        chosen.texts.extend(lacks);
        Ok(chosen)
    }

    /// The text of a code.
    pub fn get(&self, code: &str) -> Result<&str, String> {
        self.texts
            .get(code)
            .map(String::as_str)
            .ok_or_else(|| format!("rjecnik '{}' nema tekst '{code}'", self.language))
    }

    /// Every `"@code"` string of a contract replaced by its text; the first missing code is an error.
    pub fn resolve(&self, value: &mut Value) -> Result<(), String> {
        match value {
            Value::String(text) if text.starts_with('@') => {
                *text = self.get(&text[1..])?.to_string();
                Ok(())
            }
            Value::Array(items) => items.iter_mut().try_for_each(|item| self.resolve(item)),
            Value::Object(fields) => fields.values_mut().try_for_each(|field| self.resolve(field)),
            _ => Ok(()),
        }
    }

    pub fn codes(&self) -> impl Iterator<Item = &str> {
        self.texts.keys().map(String::as_str)
    }
}

static HOST: RwLock<Option<Result<&'static Texts, String>>> = RwLock::new(None);

/// The texts of this process, read when the first is asked for (the QNC root of this process); a
/// missing setting is the base language.
pub fn host() -> Result<&'static Texts, String> {
    if let Some(host) = HOST.read().unwrap_or_else(|poisoned| poisoned.into_inner()).as_ref() {
        return host.clone();
    }
    // A test binary speaks the base language whatever this computer chose (2026-11-01: tests
    // that look for an English message failed once the computer chose Croatian).
    let root = (!qnc_dev_diagnostics::unit_test()).then(qnc_dev_diagnostics::locate_qnc_root).flatten();
    let read = Texts::for_host(root.as_deref());
    HOST.write().unwrap_or_else(|poisoned| poisoned.into_inner()).get_or_insert_with(|| read.map(kept)).clone()
}

/// A text once given stays as long as the program runs, also when another language is spoken.
fn kept(texts: Texts) -> &'static Texts {
    Box::leak(Box::new(texts))
}

/// This process speaks `language` from now on. What already took its words keeps them, so it is for the
/// beginning of a program, before its forms are made.
pub fn speak(root: &Path, language: &str) -> Result<(), String> {
    let texts = Texts::in_language(Some(root), language)?;
    *HOST.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Ok(kept(texts)));
    Ok(())
}

/// The text of a code in this computer's language, for words the code of a block shows.
/// A code the dictionary lacks shows as the code itself (a test keeps every code used in
/// the source in every dictionary), never as a made-up text.
pub fn text(code: &'static str) -> &'static str {
    host().ok().and_then(|texts| texts.get(code).ok()).unwrap_or(code)
}

/// The text of a code with its `{name}` places filled.
pub fn fill(code: &'static str, values: &[(&str, &str)]) -> String {
    values.iter().fold(text(code).to_string(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
}

/// A contract JSON with its `@code` texts in this computer's language.
pub fn resolve_contract(json: &str) -> Result<Value, String> {
    let mut value: Value = serde_json::from_str(json).map_err(|error| error.to_string())?;
    host()?.resolve(&mut value)?;
    Ok(value)
}

/// Every `@code` a contract JSON names.
pub fn codes_in(value: &Value) -> Vec<String> {
    match value {
        Value::String(text) if text.starts_with('@') => vec![text[1..].to_string()],
        Value::Array(items) => items.iter().flat_map(codes_in).collect(),
        Value::Object(fields) => fields.values().flat_map(codes_in).collect(),
        _ => Vec::new(),
    }
}

/// The dictionary files `root` has for `language`, by name. A language is named in letters, digits and `-`.
fn files(root: Option<&Path>, language: &str) -> Vec<PathBuf> {
    let plain = !language.is_empty() && language.chars().all(|letter| letter.is_ascii_alphanumeric() || letter == '-');
    let Some(folder) = root.filter(|_| plain).map(|root| root.join(FOLDER).join(language)) else { return Vec::new() };
    let mut files: Vec<_> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
    files.retain(|path| path.extension().is_some_and(|ext| ext == "json"));
    files.sort();
    files
}

fn log(line: &str) {
    qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, format!("ui-text {line}"));
}

#[derive(serde::Deserialize)]
struct Dictionary {
    language: String,
    #[serde(default)]
    name: String,
    texts: BTreeMap<String, String>,
}

/// The languages of `root` and the ones built in: code and the language's own name, by name. Read
/// once per process, as the texts are.
pub fn languages(root: &Path) -> &'static [(String, String)] {
    static READ: OnceLock<Vec<(String, String)>> = OnceLock::new();
    READ.get_or_init(|| languages_of(root))
}

fn languages_of(root: &Path) -> Vec<(String, String)> {
    let folders = std::fs::read_dir(root.join(FOLDER)).into_iter().flatten().flatten().filter(|entry| entry.path().is_dir());
    let mut codes: BTreeSet<String> = folders.map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
    codes.extend(DICTIONARIES.iter().map(|(code, _)| code.to_string()));
    let read = codes.into_iter().filter_map(|code| Texts::of(Some(root), &code).map_err(|error| log(&error)).ok());
    let mut languages: Vec<_> = read.map(|texts| if texts.name.is_empty() { (texts.language.clone(), texts.language) } else { (texts.language, texts.name) }).collect();
    languages.sort_by_key(|(_, name)| name.to_lowercase());
    languages
}

/// The setting file of the interface language (user 2026-11-24: "jezik po korisniku"): the
/// user's, else the computer's (`qnc-user-settings`).
pub const SETTING_FILE: &str = "ui-language.json";

/// The interface language the user signed in chose, else the one the computer chose, else
/// the one the system speaks (user 2026-12-27: "jezik se cita iz sustava"), else the base one.
/// The texts shown change only when QNC starts again.
pub fn chosen_language(root: &Path) -> String {
    qnc_user_settings::read_from(root, SETTING_FILE)
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str::<Setting>(&text).ok())
        .map_or_else(|| system_language(root), |setting| setting.language)
}

/// The first language of the system QNC has a dictionary for.
fn system_language(root: &Path) -> String {
    let known = languages(root);
    system::languages().into_iter().find(|code| known.iter().any(|(has, _)| has == code)).unwrap_or_else(|| BASE_LANGUAGE.to_string())
}

/// Keeps `language` as the interface language of the user signed in (a setting of the user,
/// not of a project); only a language QNC has a dictionary for.
pub fn choose_language(root: &Path, language: &str) -> Result<(), String> {
    Texts::of(Some(root), language)?;
    qnc_user_settings::write(root, SETTING_FILE, &serde_json::json!({ "language": language }).to_string())
}

#[derive(serde::Deserialize)]
struct Setting {
    language: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_become_texts_and_a_missing_code_is_an_error() {
        let texts = Texts::for_language(BASE_LANGUAGE).unwrap();
        let mut contract = serde_json::json!({ "label": "@ingest.import", "symbol": ">", "list": ["@common.cancel"] });
        texts.resolve(&mut contract).unwrap();
        assert_eq!(contract["label"], "Import");
        assert_eq!(contract["symbol"], ">", "a symbol is not a word");
        assert_eq!(contract["list"][0], "Cancel");
        assert!(texts.resolve(&mut serde_json::json!("@no.such.code")).is_err());
        assert!(Texts::for_language("xx").is_err(), "no made-up language");
    }

    #[test]
    fn the_chosen_language_is_kept_for_the_user_and_only_one_qnc_knows() {
        let root = std::env::temp_dir().join(format!("qnc-ui-language-{}", std::process::id()));
        std::fs::create_dir_all(root.join("data")).unwrap();
        assert_eq!(chosen_language(&root), BASE_LANGUAGE, "nothing chosen: English");
        choose_language(&root, "hr").unwrap();
        assert_eq!(chosen_language(&root), "hr");
        assert!(choose_language(&root, "xx").is_err());
        assert_eq!(chosen_language(&root), "hr", "a refused language changes nothing");
        assert!(qnc_user_settings::user_file(&root, SETTING_FILE).unwrap().is_file(), "kept in the user's folder");
        assert!(!qnc_user_settings::computer_file(&root, SETTING_FILE).exists(), "the computer's setting is not written");
        assert!(languages_of(&root).iter().any(|(code, name)| code == "hr" && name == "Hrvatski"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn every_code_of_the_layout_contracts_is_in_every_dictionary() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/ui");
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "json") {
                let contract: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
                for (language, _) in DICTIONARIES {
                    let texts = Texts::for_language(language).unwrap();
                    for code in codes_in(&contract) {
                        assert!(texts.get(&code).is_ok(), "{}: '{language}' lacks '{code}'", path.display());
                    }
                }
            }
        }
    }

    #[test]
    fn every_code_the_source_uses_is_in_every_dictionary() {
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut files = Vec::new();
        let mut dirs = vec![crates];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() && !path.ends_with("target") {
                    dirs.push(path);
                } else if path.extension().is_some_and(|ext| ext == "rs") {
                    files.push(path);
                }
            }
        }
        for file in files {
            let source = std::fs::read_to_string(&file).unwrap();
            for marker in ["qnc_ui_text::text(\"", "qnc_ui_text::fill(\""] {
                for part in source.split(marker).skip(1) {
                    let code = part.split('"').next().unwrap();
                    for (language, _) in DICTIONARIES {
                        assert!(Texts::for_language(language).unwrap().get(code).is_ok(), "{}: '{language}' lacks '{code}'", file.display());
                    }
                }
            }
        }
    }

    #[test]
    fn every_dictionary_has_the_codes_of_the_base_one() {
        let base = Texts::for_language(BASE_LANGUAGE).unwrap();
        for (language, _) in DICTIONARIES {
            let other = Texts::for_language(language).unwrap();
            for code in base.codes() {
                assert!(other.get(code).is_ok(), "'{language}' lacks '{code}'");
            }
        }
    }
    #[test]
    fn every_text_fills_the_places_of_the_english_one() {
        let places = |text: &str| -> BTreeSet<String> { text.split('{').skip(1).filter_map(|rest| rest.split_once('}').map(|(name, _)| name.to_string())).collect() };
        let base = Texts::for_language(BASE_LANGUAGE).unwrap();
        for (language, _) in DICTIONARIES {
            let other = Texts::for_language(language).unwrap();
            assert!(!other.name.is_empty(), "'{language}' says its own name");
            for code in other.codes() {
                let english = base.get(code).unwrap_or_else(|_| panic!("'{language}' has '{code}', English has not"));
                assert_eq!(places(other.get(code).unwrap()), places(english), "'{language}' '{code}'");
            }
        }
    }

    #[test]
    fn a_folder_of_the_root_is_a_language_and_a_text_it_lacks_is_english() {
        let root = std::env::temp_dir().join(format!("qnc-ui-languages-{}", std::process::id()));
        let folder = root.join(FOLDER).join("sl");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::create_dir_all(root.join("data")).unwrap();
        std::fs::write(folder.join("ui.json"), r#"{"language":"sl","name":"Slovenščina","texts":{"common.cancel":"Prekliči"}}"#).unwrap();
        std::fs::write(folder.join("broken.json"), "{").unwrap();
        assert!(languages_of(&root).contains(&("sl".into(), "Slovenščina".into())));
        choose_language(&root, "sl").unwrap();
        let texts = Texts::for_host(Some(&root)).unwrap();
        assert_eq!((texts.get("common.cancel").unwrap(), texts.get("ingest.import").unwrap()), ("Prekliči", "Import"));
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(Texts::for_host(Some(&root)).unwrap().language, BASE_LANGUAGE, "a language taken away: English");
        let _ = std::fs::remove_dir_all(&root);
    }
}
