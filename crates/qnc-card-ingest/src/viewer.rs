//! What the Wizard's window shows (user 2026-12-01: "forma ne radi nista, ona je samo UI"): how far
//! the ingest of its base is and the cards attached, read only. The work is the run's (`run`).

use std::path::Path;
use std::sync::mpsc::Receiver;

use crate::{CardLine, Copying, Phase, Progress, Status};

pub struct Viewer {
    read: Receiver<Progress>,
    progress: Progress,
    copying: Receiver<Option<Copying>>,
    copied: Option<Copying>,
    attached: qnc_attached_cards::AttachedCards,
    only_card: Option<String>,
    cameras: Vec<String>,
    cards: Vec<CardLine>,
}

impl Viewer {
    /// The view of the base this program is given; `only_card`: the one card it is of.
    pub fn start(root: &Path, only_card: Option<&str>) -> Self {
        Self { read: crate::watch(root), progress: Progress::default(), copying: crate::copying::watch(root), copied: None, attached: qnc_attached_cards::AttachedCards::start(root), only_card: only_card.map(str::to_ascii_lowercase), cameras: Vec::new(), cards: Vec::new() }
    }

    /// What is read now. Before the base has clips the card is still being read.
    pub fn poll(&mut self) -> Status {
        while let Ok(progress) = self.read.try_recv() {
            self.progress = progress;
        }
        while let Ok(copied) = self.copying.try_recv() {
            self.copied = copied;
        }
        if let (Some(Ok(cards)), Some(only)) = (self.attached.poll(), &self.only_card) {
            let cards: Vec<_> = cards.into_iter().filter(|card| card.serial.eq_ignore_ascii_case(only)).collect();
            self.cards = cards
                .iter()
                .map(|card| CardLine { camera: card.camera.clone().unwrap_or_default(), known_in: card.elsewhere.as_ref().map(|elsewhere| elsewhere.base_label.clone()), new: card.elsewhere.as_ref().map_or(0, |elsewhere| elsewhere.new) })
                .collect();
            self.cameras = cards.into_iter().filter_map(|card| card.camera).collect();
        }
        let phase = match () {
            _ if self.progress.complete() => Phase::Done,
            _ if self.progress.clips > 0 => Phase::Making,
            _ => Phase::Selecting,
        };
        Status { phase, progress: self.progress, copying: self.copied.clone(), cameras: self.cameras.clone(), cards: self.cards.clone(), message: String::new() }
    }
}
