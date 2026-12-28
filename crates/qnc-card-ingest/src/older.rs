//! The clips of an older day on the card (user 2026-12-27: "ako postoje prikazes obavijest i
//! pitanje"): the latest day is copied at once, the user is told what else is on the card and asked
//! whether it is imported too. Until the answer the card stays in and the ingest is not over.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use qnc_ingest_base::OlderDay;
use qnc_wizard_text::{fill, text};

const YES: &str = "yes";
/// How many days the question names one by one.
const DAYS: usize = 4;

#[derive(Default)]
enum Step {
    #[default]
    NotAsked,
    Asking(qnc_tray::Question),
    /// The user said yes: the clips go to the import; a card back in is not asked about again.
    Yes,
    No,
}

pub(crate) struct Older {
    root: PathBuf,
    camera: String,
    step: Step,
    clips: BTreeSet<String>,
}

impl Older {
    pub fn new(root: &Path) -> Self {
        Self { root: root.to_path_buf(), camera: String::new(), step: Step::NotAsked, clips: BTreeSet::new() }
    }

    /// The card was read into the base: the clips of older days are left out and the user is asked.
    pub fn found(&mut self, camera: &str) {
        if matches!(self.step, Step::Yes) {
            return;
        }
        let days = match qnc_ingest_base::older(&self.root) {
            Ok(days) => days,
            Err(error) => return crate::log(format!("ai-card-ingest older clips not read: {error}")),
        };
        self.camera = camera.to_string();
        self.clips = days.iter().flat_map(|day| day.clips.iter().cloned()).collect();
        let asking = !self.clips.is_empty() && !matches!(self.step, Step::No);
        // Left out before the import starts; nothing older clears what an earlier run left out.
        if let Err(error) = self.hold(asking) {
            // Not written, they cannot be left out: everything is imported, as without older clips.
            crate::log(format!("ai-card-ingest older clips not left out, imported too: {error}"));
            self.clips.clear();
            return;
        }
        if !asking || matches!(self.step, Step::Asking(_)) {
            return;
        }
        let said = question(&self.camera, &days);
        crate::log(format!("ai-card-ingest older clips: {}", days.iter().map(|day| format!("{} {}", day.day, day.clips.len())).collect::<Vec<_>>().join(", ")));
        match qnc_tray::Question::ask(&text("card_ingest.older_title"), &said, &[(YES, text("card_ingest.older_yes")), ("no", text("card_ingest.older_no"))], YES) {
            Ok(question) => self.step = Step::Asking(question),
            Err(error) => {
                crate::log(format!("ai-card-ingest older clips cannot be asked about, imported too: {error}"));
                self.let_in();
            }
        }
    }

    fn hold(&self, asking: bool) -> Result<(), String> {
        qnc_ingest_base::hold(&self.root, &self.clips.iter().cloned().collect::<Vec<_>>(), asking)
    }

    /// Yes: nothing is left out any more.
    fn let_in(&mut self) -> bool {
        self.step = Step::Yes;
        match qnc_ingest_base::hold(&self.root, &[], false) {
            Ok(()) => true,
            Err(error) => {
                crate::log(format!("ai-card-ingest older clips not let in: {error}"));
                false
            }
        }
    }

    /// Takes the answer when it has come; true once, when the older clips are to be imported.
    pub fn answered(&mut self) -> bool {
        let Step::Asking(question) = &mut self.step else { return false };
        let Some(answer) = question.poll() else { return false };
        crate::log(format!("ai-card-ingest older clips: answer {answer:?}"));
        if answer.as_deref() == Ok(YES) {
            return self.let_in();
        }
        self.step = Step::No;
        if let Err(error) = self.hold(false) {
            crate::log(format!("ai-card-ingest older clips: the answer is not written: {error}"));
        }
        false
    }

    pub fn asking(&self) -> bool {
        matches!(self.step, Step::Asking(_))
    }

}

/// A day of a camera's clock as it is written here: `18. 12. 2026.`.
fn day(day: &str) -> String {
    let parts: Vec<&str> = day.split('-').collect();
    match parts.as_slice() {
        [year, month, day] => fill("card_ingest.older_date", &[("day", day.trim_start_matches('0')), ("month", month.trim_start_matches('0')), ("year", year)]),
        _ => day.to_string(),
    }
}

fn question(camera: &str, days: &[OlderDay]) -> String {
    let line = |name: &str, clips: usize, seconds: f64| {
        let seconds = seconds.round() as u64;
        fill("card_ingest.older_day", &[("day", name), ("clips", &clips.to_string()), ("time", &format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60))])
    };
    let mut lines = vec![fill("card_ingest.older_found", &[("camera", camera)]), String::new()];
    lines.extend(days.iter().take(DAYS).map(|of| line(&day(&of.day), of.clips.len(), of.seconds)));
    if days.len() > DAYS {
        let rest = &days[DAYS..];
        lines.push(line(&text("card_ingest.older_rest"), rest.iter().map(|day| day.clips.len()).sum(), rest.iter().map(|day| day.seconds).sum()));
    }
    lines.extend([String::new(), text("card_ingest.older_ask")]);
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_question_names_the_days_and_sums_up_the_rest() {
        let days: Vec<OlderDay> = (1..=6).map(|n| OlderDay { day: format!("2026-12-0{n}"), clips: vec!["a".into(), "b".into()], seconds: 61.0 }).collect();
        let said = question("Sony", &days);
        assert_eq!(said.lines().filter(|line| line.contains("0:01:01")).count(), 4);
        assert_eq!(said.lines().filter(|line| line.contains("0:02:02")).count(), 1, "{said}");
        assert!(said.contains("Sony") && !said.contains("2026-12-01"));
    }
}
