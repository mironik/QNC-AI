//! Lists the dictionaries of `languages/<code>/*.json`, so a language is a folder and never a line
//! of code. The program keeps this copy for a file its root does not have.

use std::path::Path;

fn main() {
    let languages = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../languages").canonicalize().expect("the folder languages");
    println!("cargo:rerun-if-changed={}", languages.display());
    let mut list = String::from("&[\n");
    for language in sorted(&languages).iter().filter(|path| path.is_dir()) {
        println!("cargo:rerun-if-changed={}", language.display());
        list += &format!("({:?}, &[", language.file_name().unwrap().to_string_lossy());
        for file in sorted(language).iter().filter(|path| path.extension().is_some_and(|ext| ext == "json")) {
            println!("cargo:rerun-if-changed={}", file.display());
            list += &format!("include_str!({:?}), ", file.to_string_lossy());
        }
        list += "]),\n";
    }
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("languages.rs"), list + "]").unwrap();
}

fn sorted(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut paths: Vec<_> = std::fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().path()).collect();
    paths.sort();
    paths
}
