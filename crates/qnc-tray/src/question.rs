//! A question asked by a program without a tray and without a window: the question program
//! (`qnc-ai-ask`, above every window) beside it. The question goes away with its asker.

use std::io::Read;
use std::process::{Child, Command, Stdio};

pub struct Question(Child);

impl Question {
    /// Asks with the buttons given (code, label); Enter chooses `enter`.
    pub fn ask(title: &str, text: &str, buttons: &[(&str, String)], enter: &str) -> Result<Self, String> {
        let program = std::env::current_exe().map_err(|error| error.to_string())?.with_file_name(format!("qnc-ai-ask{}", std::env::consts::EXE_SUFFIX));
        let labels: Vec<String> = buttons.iter().map(|(code, label)| format!("{code}={label}")).collect();
        Command::new(&program)
            .args(["--title", title, "--text", text, "--buttons", &labels.join(","), "--enter", enter])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map(Self)
            .map_err(|error| format!("{}: {error}", program.display()))
    }

    /// The code answered once it is answered (`cancel` when the window was closed); an error when the
    /// question ended without an answer.
    pub fn poll(&mut self) -> Option<Result<String, String>> {
        match self.0.try_wait() {
            Ok(None) => None,
            Ok(Some(status)) => {
                let mut said = String::new();
                if let Some(mut out) = self.0.stdout.take() {
                    let _ = out.read_to_string(&mut said);
                }
                let said = said.trim().to_string();
                Some(if said.is_empty() { Err(format!("no answer ({status})")) } else { Ok(said) })
            }
            Err(error) => Some(Err(error.to_string())),
        }
    }
}

impl Drop for Question {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}
