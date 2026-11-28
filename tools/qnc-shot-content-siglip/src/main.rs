//! The shot-content plug-in program (contract `qnc.shot-content` 2): a SigLIP model in pure
//! Rust, loaded once and kept for the next job, below the player and the desktop. It is given the
//! pictures themselves and the model's name, finds the model in the AI catalog of the computer it
//! runs on, and writes nothing.

use std::path::PathBuf;

use qnc_shot_content::{PicturesRequest, Texts, TextsRequest};
use qnc_siglip::Siglip;

#[derive(Default)]
struct Engine {
    model: Option<(PathBuf, Siglip)>,
}

impl Engine {
    fn model(&mut self, name: &str) -> Result<&Siglip, String> {
        let folder = qnc_ai_catalog::installed_model(name)?;
        let folder = folder.as_path();
        if self.model.as_ref().map(|(loaded, _)| loaded.as_path()) != Some(folder) {
            let mut model = Siglip::load(folder)?;
            // The pictures on ONNX Runtime when the model has its picture side as ONNX and the
            // runtime is beside this program (user 2026-11-28: SigLIP 2.3x faster, the same
            // vectors); else on candle as before.
            match runtime().and_then(|runtime| model.use_onnx(folder, &runtime)) {
                Ok(()) => log("siglip pictures on onnx runtime".into()),
                Err(error) => log(format!("siglip pictures on candle: {error}")),
            }
            self.model = Some((folder.to_path_buf(), model));
        }
        Ok(&self.model.as_ref().expect("just loaded").1)
    }
}

/// The ONNX Runtime library beside this program (named as this system names it), as Florence-2
/// finds it.
fn runtime() -> Result<PathBuf, String> {
    let name = format!("{}onnxruntime{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or("the program has no folder")?;
    Some(dir.join(&name)).filter(|path| path.is_file()).ok_or_else(|| format!("{name} is not in {}", dir.display()))
}

fn log(line: String) {
    qnc_dev_diagnostics::log_line(qnc_dev_diagnostics::DiagnosticsStream::Player, line);
}

impl qnc_shot_content::Engine for Engine {
    fn pictures(&mut self, request: &PicturesRequest) -> Result<Vec<Vec<f32>>, String> {
        let pictures = request
            .pictures
            .iter()
            .enumerate()
            .map(|(n, picture)| image::load_from_memory(&picture.0).map(|image| image.into_rgb8()).map_err(|e| format!("picture {n}: {e}")))
            .collect::<Result<Vec<_>, _>>()?;
        self.model(&request.model)?.pictures(&pictures)
    }

    fn texts(&mut self, request: &TextsRequest) -> Result<Texts, String> {
        let model = self.model(&request.model)?;
        let (scale, bias) = model.scoring();
        Ok(Texts { vectors: model.texts(&request.texts)?, scale, bias })
    }
}

fn main() {
    qnc_dev_diagnostics::log_panics("qnc-shot-content-siglip");
    // The lowest priority: below the transcription the user waits for (user 2026-11-14:
    // "montaža ne može početi bez prijepisa"), the player and the desktop.
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetPriorityClass, IDLE_PRIORITY_CLASS};
        SetPriorityClass(GetCurrentProcess(), IDLE_PRIORITY_CLASS);
    }
    let mut engine = Engine::default();
    if let Err(error) = qnc_shot_content::serve("qnc.shot-content.siglip", env!("CARGO_PKG_VERSION"), "siglip (candle)", &mut engine) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
