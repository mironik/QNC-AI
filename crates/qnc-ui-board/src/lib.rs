//! A board of the interface (user 2026-12-27: "UI je potpuno odvojen iz koda.. UI je tabla, nista ne
//! radi"). A board is a file (`contracts/boards/*.board.json`): what stands where, in what words (codes of
//! the dictionary) and which code each thing sends. The resources of the gui-kit draw it in the one
//! style. The values come from the caller, and what was pressed goes back to it as a code; the board
//! does nothing by itself and has neither a colour nor a measure.

use std::collections::BTreeMap;

use eframe::egui::{self, load::SizedTexture, Id, Ui};
pub use qnc_ui_kit::{AxisMark, Change, Dot, MarkKind, Part};
use serde::Deserialize;

mod draw;
mod media;

pub const MODULE_ID: &str = "qnc.module.ui-board";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Board {
    /// Its name; the places of its fields go by it.
    pub board: String,
    /// The window it opens in, when it has one.
    pub window: Option<Window>,
    pub rows: Vec<Row>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Window {
    pub title: String,
    pub stands: Stands,
    /// Names of sizes in the style.
    pub width: String,
    pub height: Option<String>,
    /// The sign at the right of the title and the code it sends.
    pub shuts: Option<Shuts>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Shuts {
    pub icon: String,
    pub code: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stands {
    /// Asks: over a shade in the middle.
    Asking,
    Middle,
    /// Under the bar of the window, at the right.
    UnderBar,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Row {
    /// Shown only while this value is on (or has something in it).
    #[serde(rename = "if")]
    pub when: Option<String>,
    #[serde(flatten)]
    pub is: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    Title,
    Heading,
    #[default]
    Plain,
    Muted,
    Small,
    Error,
    /// Ready, done, approved.
    Done,
}

/// A button: its words, the code it sends, what it is.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Button {
    pub text: String,
    pub code: String,
    #[serde(default)]
    pub kind: ButtonKind,
    /// The value that says it is on, and the one that must be on for it to work.
    pub on: Option<String>,
    pub works: Option<String>,
    #[serde(rename = "if")]
    pub when: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonKind {
    Main,
    #[default]
    Plain,
    Small,
    Danger,
    Filled,
}

/// One of a few to choose: the code kept as the value, and its words.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub code: String,
    pub text: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Head {
    pub text: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sign {
    pub icon: String,
    pub code: String,
    pub hint: Option<String>,
    pub on: Option<String>,
}

/// A track of an axis: its name and what it shows.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrackRow {
    /// Under pictures: the parts already used, lightly grey.
    pub used: Option<String>,
    pub shows: Shows,
    pub value: String,
    pub label: String,
    /// The line of the level over a sound.
    pub level: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shows {
    Pictures,
    Sound,
    Parts,
    Words,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum Kind {
    /// Words of the board (`text`) or of the caller (`value`).
    Words { text: Option<String>, value: Option<String>, #[serde(default)] tone: Tone },
    /// A space, by its name in the style.
    Space { size: String },
    Rule,
    /// A field to write in; `enter` is the code Enter sends, `beside` puts the label at its left.
    Field { value: String, label: Option<String>, hint: Option<String>, #[serde(default)] hidden: bool, #[serde(default)] beside: bool, #[serde(default)] lines: usize, enter: Option<String> },
    Buttons { items: Vec<Button> },
    /// The buttons that answer: at the right, the first one rightmost.
    Answers { items: Vec<Button> },
    /// One of a few, as buttons in a row.
    Choice { value: String, items: Vec<Choice> },
    Tabs { value: String, items: Vec<Choice> },
    Switch { value: String, items: [Choice; 2] },
    /// The entries of the caller, or those of the board.
    Menu { value: String, label: Option<String>, #[serde(default)] items: Vec<Choice> },
    Check { value: String, text: String },
    /// Entries of the caller, one chosen; as high as the style says, scrolled when there are more.
    List { value: String, entries: String, height: Option<String> },
    /// Entries of the caller with several lines each, not chosen.
    Records { entries: String },
    Progress { value: String, label: Option<String> },
    /// How far each entry is; the cross sends `code` with the entry's.
    Works { entries: String, code: String, hint: String },
    Panel { rows: Vec<Row> },
    Card { on: Option<String>, rows: Vec<Row> },
    /// A window drawn among the rows.
    Window { title: String, rows: Vec<Row> },
    /// The items of a navigation, the chosen one marked.
    Navigation { value: String, items: Vec<Choice> },
    /// The chip of a bar: words and how far.
    Chip { value: String, text: String },
    /// Cards of clips, one chosen; `tick` is the code of the box on them.
    Clips { value: String, entries: String, tick: Option<String> },
    /// A picture of the caller, `over` it words of the caller, `hint` what is said without one. `taken` says it is in the
    /// hand of the user, `lit` that it is the one in use (without it, it always is).
    Picture { value: String, over: Option<String>, hint: String, code: String, taken: Option<String>, lit: Option<String> },
    /// Tracks on one axis of time: `value` is the share where the playhead stands, `marks` stand over the tracks,
    /// outside `within` it is darker.
    Axis { value: String, tracks: Vec<TrackRow>, marks: Option<String>, within: Option<String> },
    /// How loud the sounds are, one under the other: `value` and `label` of each.
    Meters { sounds: Vec<Meter> },
    /// Sentences of words to press; `value` is the word at the playhead.
    Speech { value: String, sentences: String },
    /// Blocks of text, one chosen: the last line of an entry is its text, the ones before say what it is.
    Blocks { value: String, entries: String },
    Message { text: Option<String>, value: Option<String>, #[serde(default)] tone: Tone },
    /// States or terms with their number, chosen by pressing.
    Tags { value: String, entries: String },
    Timecode { value: String, label: Option<String>, #[serde(default)] tone: Tone },
    Key { value: String },
    /// A number changed by steps: the caller says it in words and gets -1 or 1.
    Stepper { value: String, label: Option<String> },
    Slider { value: String, label: Option<String> },
    Table { value: String, heads: Vec<Head>, entries: String },
    /// Things inside one another; `turns` is the code of the sign that opens and shuts.
    Tree { value: String, entries: String, turns: String },
    /// Names one under the other, each with a cross (`removes`), and a field for the next one (`adds`).
    Names { entries: String, value: String, removes: String, adds: String, hint: String },
    /// Buttons that are only signs.
    Signs { items: Vec<Sign> },
    /// A part that only the caller can draw: the board
    /// says where it stands, the caller gives it what it shows.
    Place { name: String },
    /// The bar of a part of a form: its cells side by side on its own ground, from edge to edge.
    Bar { cells: Vec<Cell> },
    /// Parts side by side, equally wide.
    Columns { columns: Vec<Vec<Row>> },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Meter {
    pub value: String,
    pub label: String,
}

/// A cell of a bar: as wide as its `content`, as a size of the style, or what is left (`rest`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cell {
    pub size: String,
    #[serde(default)]
    pub rows: Vec<Row>,
}

/// One of the things of a list.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Entry {
    pub code: String,
    pub lines: Vec<(ToneOf, String)>,
    /// How far it is, whether it was stopped and whether it may be.
    pub share: f32,
    pub count: String,
    pub stopped: bool,
    pub stops: bool,
    pub picture: Option<SizedTexture>,
    pub dots: Vec<Dot>,
    /// Ticked or chosen among several.
    pub on: bool,
    pub off: bool,
    /// How deep it is inside others, and whether it is open when it holds more.
    pub depth: usize,
    pub open: Option<bool>,
}

/// The tone of a line as the caller says it: what the words are, never how they look.
pub type ToneOf = Tone;

impl Entry {
    pub fn plain(code: impl Into<String>, words: impl Into<String>) -> Self {
        Self { code: code.into(), lines: vec![(Tone::Plain, words.into())], ..Default::default() }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    On(bool),
    Share(f32),
    Entries(Vec<Entry>),
    Picture(SizedTexture),
    Pictures(Vec<SizedTexture>),
    /// The peaks of a sound.
    Sound(Vec<f32>),
    /// The points of a line: share of the axis and height.
    Line(Vec<(f32, f32)>),
    Within(f32, f32),
    Parts(Vec<Part>),
    Marks(Vec<AxisMark>),
    Sentences(Vec<Vec<Part>>),
}

/// What the board shows, by the names the file gives. The caller keeps them.
#[derive(Debug, Clone, Default)]
pub struct Values {
    said: BTreeMap<String, Value>,
    /// The field that takes the keyboard when it is drawn next.
    focus: Option<String>,
}

impl Values {
    pub fn text(&self, name: &str) -> &str {
        match self.said.get(name) {
            Some(Value::Text(text)) => text,
            _ => "",
        }
    }

    pub fn is_on(&self, name: &str) -> bool {
        match self.said.get(name) {
            Some(Value::On(on)) => *on,
            Some(Value::Text(text)) => !text.is_empty(),
            Some(Value::Entries(entries)) => !entries.is_empty(),
            Some(_) => true,
            None => false,
        }
    }

    pub fn share(&self, name: &str) -> f32 {
        match self.said.get(name) {
            Some(Value::Share(share)) => *share,
            _ => 0.0,
        }
    }

    pub fn entries(&self, name: &str) -> &[Entry] {
        match self.said.get(name) {
            Some(Value::Entries(entries)) => entries,
            _ => &[],
        }
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        self.said.get(name)
    }

    pub fn set(&mut self, name: &str, value: Value) {
        self.said.insert(name.into(), value);
    }

    pub fn say(&mut self, name: &str, text: impl Into<String>) {
        self.set(name, Value::Text(text.into()));
    }

    pub fn turn(&mut self, name: &str, on: bool) {
        self.set(name, Value::On(on));
    }

    pub fn list(&mut self, name: &str, entries: Vec<Entry>) {
        self.set(name, Value::Entries(entries));
    }

    /// The keyboard goes to the field `name`.
    pub fn focus(&mut self, name: &str) {
        self.focus = Some(name.into());
    }
}

/// What was pressed: the code the file gives it; `entry` is the one of a list it was pressed on. A value
/// changed on the board is already in the values and is told by its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    pub code: String,
    pub entry: Option<String>,
}

/// Draws the resource of a place, by the name the file gives it.
pub type Places<'a> = dyn FnMut(&str, &mut Ui) -> Option<Said> + 'a;

impl Board {
    /// The board of a file; one that cannot be read is an error of the program.
    pub fn read(file: &str) -> Self {
        serde_json::from_str(file).unwrap_or_else(|error| panic!("a board file: {error}"))
    }

    /// Where the field `value` of this board is, for the keyboard.
    pub fn field(&self, value: &str) -> Id {
        Id::new(("qnc-ui-board", self.board.as_str(), value))
    }

    /// Draws the board where `ui` stands.
    pub fn show(&self, ui: &mut Ui, values: &mut Values) -> Option<Said> {
        self.show_with(ui, values, &mut |name, _| panic!("board {}: nothing given for the place '{name}'", self.board))
    }

    /// As `show`; `places` draws the resource of each place by its name and gives what was pressed on it.
    pub fn show_with(&self, ui: &mut Ui, values: &mut Values, places: &mut Places<'_>) -> Option<Said> {
        draw::rows(self, ui, &self.rows, values, places)
    }

    /// Draws the board in its window over `ctx`; `bar` is how high the bar of the window is.
    pub fn show_window(&self, ctx: &egui::Context, bar: f32, values: &mut Values) -> Option<Said> {
        let window = self.window.as_ref()?;
        let screen = ctx.screen_rect();
        let gap = qnc_style::size("space.normal");
        let stands = match window.stands {
            Stands::Asking => qnc_ui_kit::Stands::Asking,
            Stands::Middle => qnc_ui_kit::Stands::Middle,
            Stands::UnderBar => qnc_ui_kit::Stands::Under(egui::pos2(screen.right() - gap, bar + gap)),
        };
        let around = 2.0 * (qnc_style::size("dialog.margin") + qnc_ui_kit::window_rim());
        // Never larger than the window it lies over.
        let fits = |name: &String, room: f32| qnc_style::size(name).min(room - around - 2.0 * gap);
        let size = (fits(&window.width, screen.width()), window.height.as_ref().map(|name| fits(name, screen.height() - bar)));
        qnc_ui_kit::window(ctx, &self.board, stands, size, |ui| {
            let title = words(&window.title);
            let mut said = None;
            match &window.shuts {
                Some(shuts) => {
                    let icon = qnc_ui_kit::Icon::named(&shuts.icon).unwrap_or_else(|| panic!("board {}: no sign '{}'", self.board, shuts.icon));
                    if qnc_ui_kit::window_title(ui, &self.board, &title, icon) {
                        said = Some(Said { code: shuts.code.clone(), entry: None });
                    }
                }
                None => {
                    ui.label(qnc_ui_kit::title(title));
                }
            }
            ui.add_space(qnc_style::size("space.normal"));
            self.show(ui, values).or(said)
        })
    }
}

/// The words of a code of the dictionary.
fn words(code: &str) -> String {
    qnc_wizard_text::text(code)
}

#[cfg(test)]
mod tests;
