//! What is open in the form and what its codes do to it, with test clips.

use qnc_ui_board::{Value, Values};
use qnc_wizard_text::text;

/// How long a test clip is, and where its first picture is on the clock of the camera.
pub const LENGTH: f32 = 28.0;
pub const STARTS: u32 = 10 * 3600 + 21 * 60 + 30;
pub const FPS: f32 = 50.0;
pub const CLIPS: usize = 6;
/// The clips without a transcript.
pub const SILENT: [usize; 2] = [3, 5];

/// A word and when it is said, in seconds of the clip.
pub struct Word {
    pub text: String,
    pub from: f32,
    pub to: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Statement {
    pub id: usize,
    pub name: String,
    pub role: String,
    pub parts: Vec<Piece>,
}

/// A part of a statement: its clip, IN and OUT, and how it is joined to the part before it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub clip: usize,
    pub from: f32,
    pub to: f32,
    /// The code of the words of the joint.
    pub joint: &'static str,
}

pub const CUT: &str = "statement.join_cut";

impl Piece {
    /// The same place of the same clip, whatever the joint.
    pub fn is(&self, clip: usize, (from, to): (f32, f32)) -> bool {
        (self.clip, self.from, self.to) == (clip, from, to)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    /// Who speaks in the statement being made.
    New,
    /// Who speaks in the chosen one.
    Caption,
    Join,
    /// The same clip, IN and OUT are a statement already.
    Exists,
    Zoom,
}

pub struct Desk {
    pub clip: usize,
    pub sentences: Vec<Vec<Word>>,
    pub playhead: f32,
    pub mark_in: Option<f32>,
    pub mark_out: Option<f32>,
    /// The word pressed first, until the last one is.
    first: Option<usize>,
    pub taken: Option<&'static str>,
    pub statements: Vec<Statement>,
    pub chosen: Option<usize>,
    /// The part of the chosen statement that is open.
    pub part: usize,
    /// IN and OUT as they were when the zoom took one.
    before: (Option<f32>, Option<f32>),
    pub asks: Option<Ask>,
    /// The clips with a tick on them.
    pub ticked: Vec<usize>,
    made: usize,
}

impl Default for Desk {
    fn default() -> Self {
        Self { clip: 0, sentences: spoken(), playhead: 0.0, mark_in: None, mark_out: None, first: None, taken: None, statements: Vec::new(), chosen: None, part: 0, before: (None, None), asks: None, ticked: Vec::new(), made: 0 }
    }
}

/// The test words said one after another with a stop after each sentence.
fn spoken() -> Vec<Vec<Word>> {
    let said = text("resources.speech");
    let words = said.split_whitespace().count() as f32;
    let sentences: Vec<&str> = said.split_inclusive('.').map(str::trim).filter(|sentence| !sentence.is_empty()).collect();
    let (stop, before) = (1.2, 1.0);
    let each = (LENGTH - before - stop * sentences.len() as f32) / words;
    let mut at = before;
    sentences
        .iter()
        .map(|sentence| {
            let words = sentence.split_whitespace().map(|word| {
                at += each;
                Word { text: word.into(), from: at - each, to: at - 0.15 * each }
            });
            let words: Vec<Word> = words.collect();
            at += stop;
            words
        })
        .collect()
}

impl Desk {
    pub fn words(&self) -> Vec<&Word> {
        self.sentences.iter().flatten().collect()
    }

    /// IN and OUT when both stand.
    pub fn marked(&self) -> Option<(f32, f32)> {
        Some((self.mark_in?, self.mark_out?)).filter(|(from, to)| from < to)
    }

    pub fn waits_for_last(&self) -> bool {
        self.first.is_some()
    }

    /// A word pressed: the first is IN, the second OUT, with the stops around them; the next begins anew.
    fn press_word(&mut self, at: usize) {
        let words = self.words();
        let Some(word) = words.get(at) else { return };
        let here = word.from;
        let (first, last) = match self.first {
            Some(first) => (first.min(at), Some(first.max(at))),
            None => (at, None),
        };
        let from = if first == 0 { 0.0 } else { words[first - 1].to };
        let to = last.map(|last| words.get(last + 1).map_or(LENGTH, |next| next.from));
        (self.mark_in, self.mark_out, self.playhead) = (Some(from), to, here);
        self.first = if last.is_none() { Some(at) } else { None };
        self.taken = None;
    }

    fn clear(&mut self) {
        (self.mark_in, self.mark_out, self.first, self.taken) = (None, None, None, None);
    }

    fn open(&mut self, clip: usize) {
        self.clear();
        (self.clip, self.playhead) = (clip, 0.0);
    }

    /// The playhead goes there, and with it the mark in the hand; IN stays before OUT.
    fn go(&mut self, to: f32) {
        self.playhead = to.clamp(0.0, LENGTH);
        let one = 1.0 / FPS;
        match self.taken {
            Some("in") => self.mark_in = Some(self.playhead.min(self.mark_out.unwrap_or(LENGTH) - one)),
            Some("out") => self.mark_out = Some(self.playhead.max(self.mark_in.unwrap_or(0.0) + one)),
            _ => {}
        }
    }

    /// Takes IN or OUT in the hand and goes to it; the zoom opens on it.
    fn take(&mut self, mark: &'static str) {
        if self.asks != Some(Ask::Zoom) {
            self.before = (self.mark_in, self.mark_out);
        }
        self.taken = Some(mark);
        self.playhead = if mark == "in" { self.mark_in } else { self.mark_out }.unwrap_or(self.playhead);
        if self.marked().is_some() {
            self.asks = Some(Ask::Zoom);
        }
    }

    /// Opens a part of the chosen statement: its clip with its IN and OUT.
    fn open_part(&mut self, at: usize) {
        if let Some(piece) = self.chosen_one().and_then(|statement| statement.parts.get(at).copied()) {
            self.open(piece.clip);
            (self.part, self.mark_in, self.mark_out, self.playhead) = (at, Some(piece.from), Some(piece.to), piece.from);
        }
    }

    /// What is marked, as a part of a statement.
    fn piece(&self, joint: &'static str) -> Option<Piece> {
        self.marked().map(|(from, to)| Piece { clip: self.clip, from, to, joint })
    }

    /// The statement of one part that is what is marked.
    fn twin(&self) -> Option<usize> {
        let marked = self.marked()?;
        self.statements.iter().find(|statement| matches!(statement.parts.as_slice(), [one] if one.is(self.clip, marked))).map(|statement| statement.id)
    }

    /// The open part goes one place earlier or later; the joints stay where they are.
    fn move_part(&mut self, to: Option<usize>) {
        let from = self.part;
        if let (Some(to), Some(statement)) = (to, self.chosen_one()) {
            if to < statement.parts.len() {
                statement.parts.swap(from, to);
                let joint = statement.parts[from].joint;
                statement.parts[from].joint = std::mem::replace(&mut statement.parts[to].joint, joint);
                self.part = to;
            }
        }
    }

    fn chosen_one(&mut self) -> Option<&mut Statement> {
        let chosen = self.chosen?;
        self.statements.iter_mut().find(|statement| statement.id == chosen)
    }

    /// Does what `code` says; the answer is a text to copy.
    pub fn act(&mut self, code: &str, entry: Option<&str>, values: &mut Values) -> Option<String> {
        let number = entry.and_then(|entry| entry.parse::<usize>().ok());
        match (code, number) {
            ("clip", Some(clip)) if clip != self.clip || self.chosen.is_some() => {
                self.open(clip);
                self.chosen = None;
            }
            ("word", Some(word)) => self.press_word(word),
            ("playhead", _) => self.go(values.share("playhead") * LENGTH),
            ("step_back", _) => self.go(self.playhead - 1.0 / FPS),
            ("step_forth", _) => self.go(self.playhead + 1.0 / FPS),
            ("tick", Some(clip)) => match self.ticked.iter().position(|ticked| *ticked == clip) {
                Some(at) => drop(self.ticked.remove(at)),
                None => self.ticked.push(clip),
            },
            ("mark_in", _) => {
                self.first = None;
                self.mark_in = Some(self.playhead);
                self.mark_out = self.mark_out.filter(|out| *out > self.playhead);
            }
            ("mark_out", _) => {
                self.first = None;
                self.mark_out = Some(self.playhead);
                self.mark_in = self.mark_in.filter(|mark| *mark < self.playhead);
            }
            ("marks" | "zoom_marks", _) => self.take(if entry == Some("in") { "in" } else { "out" }),
            ("zoom_in", _) => self.take("in"),
            ("zoom_out", _) => self.take("out"),
            ("zoom_player" | "zoom_save", _) => {
                self.taken = None;
                self.before = (self.mark_in, self.mark_out);
                if code == "zoom_player" {
                    self.playhead = self.mark_in.unwrap_or(self.playhead);
                }
            }
            ("zoom_cancel" | "zoom_shut", _) => {
                // What was not saved goes back; the zoom stays until it is shut.
                if self.taken.take().is_some() {
                    (self.mark_in, self.mark_out) = self.before;
                }
                if code == "zoom_shut" {
                    self.asks = None;
                }
            }
            ("zoom_head", _) => {
                if let Some((from, to)) = self.zoomed() {
                    self.go(from + values.share("zoom_head") * (to - from));
                }
            }
            ("shot", Some(shot)) => {
                let (_, from, to) = SHOTS[shot];
                self.clear();
                (self.mark_in, self.mark_out, self.playhead) = (Some(from), Some(to), from);
            }
            ("statement" | "used", Some(id)) => {
                self.chosen = Some(id);
                self.open_part(0);
            }
            ("part", Some(at)) => self.open_part(at),
            ("part_up", _) => self.move_part(self.part.checked_sub(1)),
            ("part_down", _) => self.move_part(Some(self.part + 1)),
            ("part_out", _) => {
                let at = self.part;
                if let Some(statement) = self.chosen_one().filter(|statement| statement.parts.len() > 1) {
                    statement.parts.remove(at);
                    statement.parts[0].joint = CUT;
                    self.open_part(0);
                }
            }
            ("play", _) => values.turn("plays", !values.is_on("plays")),
            ("monitor_on" | "monitor_auto", _) => values.turn("monitor_is_on", code == "monitor_on"),
            ("normalize", _) => values.turn("normalizes", !values.is_on("normalizes")),
            ("assist", _) => values.turn("assists", !values.is_on("assists")),
            ("find_next", _) => self.find(values.text("find")),
            ("copy", _) => {
                let words = self.words();
                let marked = self.marked();
                let text: Vec<&str> = words.iter().filter(|word| marked.is_none_or(|within| inside(word, within))).map(|word| word.text.as_str()).collect();
                return Some(text.join(" "));
            }
            ("add", _) if self.twin().is_some() => self.asks = Some(Ask::Exists),
            ("add", _) if self.marked().is_some() => self.ask(Ask::New, values),
            ("overwrite", _) => {
                self.chosen = self.twin();
                self.open_part(0);
                self.asks = None;
            }
            ("caption", _) if self.chosen.is_some() => self.ask(Ask::Caption, values),
            ("add_part", _) => self.asks = Some(Ask::Join),
            ("join_cut" | "join_smooth" | "join_blic", _) => {
                let part = self.piece(match code {
                    "join_smooth" => "statement.join_smooth",
                    "join_blic" => "statement.join_blic",
                    _ => CUT,
                });
                if let (Some(part), Some(statement)) = (part, self.chosen_one()) {
                    statement.parts.push(part);
                }
                self.asks = None;
                self.clear();
            }
            ("update", _) => {
                let (at, part) = (self.part, self.piece(CUT));
                if let (Some(part), Some(was)) = (part, self.chosen_one().and_then(|statement| statement.parts.get_mut(at))) {
                    *was = Piece { joint: was.joint, ..part };
                }
            }
            ("delete", _) => {
                let chosen = self.chosen.take();
                self.statements.retain(|statement| Some(statement.id) != chosen);
                self.clear();
            }
            ("caption_save", _) => self.save(values),
            ("ask_cancel", _) => self.asks = None,
            _ => {}
        }
        None
    }

    fn ask(&mut self, ask: Ask, values: &mut Values) {
        self.asks = Some(ask);
        let was = if ask == Ask::Caption { self.chosen_one().map(|statement| (statement.name.clone(), statement.role.clone())) } else { None };
        let (name, role) = was.unwrap_or_default();
        values.say("caption_name", name);
        values.say("caption_role", role);
        values.turn("caption_needed", false);
        values.focus("caption_name");
    }

    /// Keeps who speaks; without a name nothing is kept and the question stays.
    fn save(&mut self, values: &mut Values) {
        let (name, role) = (values.text("caption_name").trim().to_string(), values.text("caption_role").trim().to_string());
        if name.is_empty() {
            values.turn("caption_needed", true);
            return values.focus("caption_name");
        }
        match (self.asks, self.piece(CUT)) {
            (Some(Ask::New), Some(part)) => {
                self.made += 1;
                self.statements.push(Statement { id: self.made, name, role, parts: vec![part] });
                (self.chosen, self.part) = (Some(self.made), 0);
                self.clear();
            }
            _ => {
                if let Some(statement) = self.chosen_one() {
                    (statement.name, statement.role) = (name, role);
                }
            }
        }
        self.asks = None;
    }

    /// The playhead on the next word with `term`, from the start when there is none after it.
    fn find(&mut self, term: &str) {
        let term = term.trim().to_lowercase();
        let words = self.words();
        let found = |word: &&&Word| !term.is_empty() && word.text.to_lowercase().contains(&term);
        let next = words.iter().filter(found).find(|word| word.from > self.playhead + 0.001).or_else(|| words.iter().find(found)).map(|word| word.from);
        self.playhead = next.unwrap_or(self.playhead);
    }

    /// What the zoom shows: from IN to OUT and a little around, 1/13 of the picture strip at each side.
    pub fn zoomed(&self) -> Option<(f32, f32)> {
        let (from, to) = match self.before {
            (Some(from), Some(to)) => (from, to),
            _ => self.marked()?,
        };
        let around = ((to - from) / 11.0).max(1.0);
        Some(((from - around).max(0.0), (to + around).min(LENGTH)))
    }

    /// The word being said at the playhead.
    pub fn now(&self) -> Option<usize> {
        self.words().iter().position(|word| word.from <= self.playhead + 0.001 && self.playhead < word.to)
    }
}

/// Whether most of the word is between the marks.
pub fn inside(word: &Word, (from, to): (f32, f32)) -> bool {
    let middle = (word.from + word.to) / 2.0;
    from <= middle && middle <= to
}

/// The shots of the picture: what the camera does, from and to.
pub const SHOTS: [(&str, f32, f32); 3] = [("shots.camera.steady", 0.0, 11.0), ("shots.camera.zoom_in", 11.0, 15.2), ("shots.camera.pan", 16.0, 19.1)];

/// The values that stand when the form opens.
pub fn first(values: &mut Values) {
    for (name, code) in [("pool_tab", "said"), ("ai_tab", "sound")] {
        if values.text(name).is_empty() {
            values.say(name, code);
            values.turn("normalizes", true);
        }
    }
    values.set("playhead", Value::Share(0.0));
}
