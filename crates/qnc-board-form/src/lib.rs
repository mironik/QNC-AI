//! A form of the desktop from a file (`contracts/forms/*.form.json`): which panels it has, how the room is
//! split between them and what is on each (user 2026-12-27: "UI je tabla, nista ne radi"). The panels are
//! the desktop's (`qnc-float-panels`): the user moves and sizes them. What is on them are rows of a board,
//! drawn by the shared resources. The caller gives the values and gets the code of what was pressed.
//! A size in the file is the name of one in the style, `content` (as high as what is in it) or `rest`.

use std::collections::{BTreeMap, HashMap};

use eframe::egui::{self, Rect, Ui, UiBuilder, Vec2};
use qnc_board::{Layout, Node};
use qnc_float_panels::FormPanel;
use qnc_ui_board::{Board, Row, Said, Values};
use serde::Deserialize;

pub const MODULE_ID: &str = "qnc.module.board-form";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    form: String,
    root: Place,
    panels: BTreeMap<String, Panel>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Place {
    Panel(String),
    /// Side by side.
    Across(Vec<Part>),
    /// One under the other.
    Down(Vec<Part>),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    /// Only while this value is on.
    #[serde(rename = "if")]
    when: Option<String>,
    size: String,
    place: Place,
}

/// Rows under each other: `whole` to the edges of the panel, without the space around (a bar, a picture).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Strip {
    #[serde(rename = "if")]
    when: Option<String>,
    rows: Vec<Row>,
    #[serde(default)]
    whole: bool,
}

/// What is on a panel: `head` and `foot` stay, `body` between them is scrolled when there is more of it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Panel {
    title: String,
    /// The name of its colour in the style.
    face: Option<String>,
    #[serde(default)]
    head: Vec<Strip>,
    #[serde(default)]
    body: Vec<Row>,
    #[serde(default)]
    foot: Vec<Strip>,
}

struct Boards {
    title: String,
    face: Option<String>,
    head: Vec<Line>,
    body: Board,
    foot: Vec<Line>,
}

struct Line {
    when: Option<String>,
    whole: bool,
    rows: Board,
}

pub struct BoardForm {
    form: String,
    root: Place,
    panels: BTreeMap<String, Boards>,
    /// How high the feet and the panels sized by their content were when last drawn.
    heights: HashMap<String, f32>,
}

impl BoardForm {
    /// The form of a file; one that cannot be read is an error of the program.
    pub fn read(file: &str) -> Self {
        let File { form, root, panels } = serde_json::from_str(file).unwrap_or_else(|error| panic!("a form file: {error}"));
        let panels: BTreeMap<String, Boards> = panels
            .into_iter()
            .map(|(name, panel)| {
                let board = |part: String, rows| Board { board: format!("{form}.{name}.{part}"), window: None, rows };
                let lines = |part: &str, strips: Vec<Strip>| -> Vec<Line> {
                    let line = |(at, strip): (usize, Strip)| Line { when: strip.when, whole: strip.whole, rows: board(format!("{part}.{at}"), strip.rows) };
                    strips.into_iter().enumerate().map(line).collect()
                };
                let boards = Boards { title: panel.title, face: panel.face, head: lines("head", panel.head), body: board("body".into(), panel.body), foot: lines("foot", panel.foot) };
                (name, boards)
            })
            .collect();
        let mut placed = Vec::new();
        names(&root, &mut placed);
        placed.sort();
        assert!(placed.iter().eq(panels.keys()), "form {form}: every panel stands in one place, placed: {placed:?}");
        Self { form, root, panels, heights: HashMap::new() }
    }

    /// Draws the form in the room `ui` has.
    pub fn show(&mut self, ui: &mut Ui, values: &mut Values) -> Option<Said> {
        let room = ui.available_rect_before_wrap();
        let mut places = Vec::new();
        self.lay(&self.root, room, values, &mut places);
        let panels: Vec<FormPanel> = places
            .into_iter()
            .map(|(name, place)| FormPanel { key: format!("{}.{name}", self.form), title: qnc_wizard_text::text(&self.panels[&name].title), place, layout: Layout { face: self.panels[&name].face.clone(), root: Node::Block { name } } })
            .collect();
        let (boards, heights) = (&self.panels, &mut self.heights);
        qnc_float_panels::show_form(ui, room, &panels, |face| {
            let [r, g, b] = qnc_style::colour(&format!("colors.{face}"));
            Some(egui::Color32::from_rgb(r, g, b))
        }, |ui, name, place| panel(ui, name, place, &boards[name], heights, values))
    }

    /// The place of every panel in `room`.
    fn lay(&self, place: &Place, room: Rect, values: &Values, places: &mut Vec<(String, Rect)>) {
        let (parts, axis) = match place {
            Place::Panel(name) => return places.push((name.clone(), room)),
            Place::Across(parts) => (parts, 0),
            Place::Down(parts) => (parts, 1),
        };
        let parts: Vec<&Part> = parts.iter().filter(|part| part.when.as_ref().is_none_or(|when| values.is_on(when))).collect();
        let gap = qnc_style::size("float.gap");
        let whole = room.size()[axis] - gap * parts.len().saturating_sub(1) as f32;
        let sizes: Vec<Option<f32>> = parts.iter().map(|part| self.size(part, whole)).collect();
        let rests = sizes.iter().filter(|size| size.is_none()).count().max(1) as f32;
        let rest = (whole - sizes.iter().flatten().sum::<f32>()).max(0.0) / rests;
        let mut at = room.min;
        for (part, size) in parts.into_iter().zip(sizes) {
            let mut size_of = room.size();
            size_of[axis] = size.unwrap_or(rest);
            self.lay(&part.place, Rect::from_min_size(at, size_of), values, places);
            at[axis] += size_of[axis] + gap;
        }
    }

    /// The size of a part, none for one that takes what is left. One not over 1 in the style is a share.
    fn size(&self, part: &Part, whole: f32) -> Option<f32> {
        match part.size.as_str() {
            "rest" => None,
            "content" => {
                let Place::Panel(name) = &part.place else { panic!("form {}: only a panel has a size of its content", self.form) };
                Some(self.heights.get(name).copied().unwrap_or_default().min(whole))
            }
            name => Some(qnc_style::size(name)).map(|size| if size <= 1.0 { size * whole } else { size.min(whole) }),
        }
    }
}

fn names(place: &Place, all: &mut Vec<String>) {
    match place {
        Place::Panel(name) => all.push(name.clone()),
        Place::Across(parts) | Place::Down(parts) => parts.iter().for_each(|part| names(&part.place, all)),
    }
}

/// Draws `board` in `at`; the answer is what was pressed and how large it was.
fn part(ui: &mut Ui, at: Rect, board: &Board, values: &mut Values) -> (Option<Said>, Vec2) {
    let mut part = ui.new_child(UiBuilder::new().id_salt(&board.board).max_rect(at));
    part.set_clip_rect(at.expand(qnc_style::size("line.thin")).intersect(ui.clip_rect()));
    let said = board.show(&mut part, values);
    (said, part.min_rect().size())
}

/// What a panel remembers of its last drawing: the sizes the next one is laid by.
struct Seen<'a> {
    ctx: egui::Context,
    sizes: &'a mut HashMap<String, f32>,
}

impl Seen<'_> {
    fn of(&self, key: &str) -> f32 {
        self.sizes.get(key).copied().unwrap_or_default()
    }

    fn keep(&mut self, key: &str, size: f32) {
        // Whole points: a size that shivers would draw the form again and again.
        let size = size.ceil();
        if self.sizes.insert(key.into(), size) != Some(size) {
            self.ctx.request_repaint();
        }
    }
}

/// One line of the panel from `top`; the answer is where the next one begins.
fn line(ui: &mut Ui, place: Rect, top: f32, line: &Line, values: &mut Values) -> (Option<Said>, f32) {
    let around = if line.whole { 0.0 } else { qnc_style::size("space.normal") };
    let top = top + around;
    let at = Rect::from_min_max(egui::pos2(place.left() + around, top), egui::pos2(place.right() - around, place.bottom().max(top)));
    let (said, size) = part(ui, at, &line.rows, values);
    (said, top + size.y)
}

fn panel(ui: &mut Ui, name: &str, place: Rect, boards: &Boards, sizes: &mut HashMap<String, f32>, values: &mut Values) -> Option<Said> {
    let pad = qnc_style::size("space.normal");
    let mut seen = Seen { ctx: ui.ctx().clone(), sizes };
    let mut said = None;
    let mut lines = |ui: &mut Ui, mut top: f32, all: &[Line], values: &mut Values| {
        for one in all {
            if one.when.as_ref().is_none_or(|when| values.is_on(when)) {
                let (this, under) = line(ui, place, top, one, values);
                said = said.take().or(this);
                top = under;
            }
        }
        top
    };
    let under_head = lines(ui, place.top(), &boards.head, values);
    let foot_key = format!("{name}/foot");
    let foot_top = (place.bottom() - seen.of(&foot_key)).max(under_head);
    let foot_high = lines(ui, foot_top, &boards.foot, values) - foot_top;
    // Rows at the foot of a panel do not lie on its edge.
    let foot_high = foot_high + if boards.foot.last().is_some_and(|line| !line.whole) { pad } else { 0.0 };
    seen.keep(&foot_key, foot_high);
    let mut whole = under_head - place.top() + foot_high;
    if !boards.body.rows.is_empty() {
        let at = Rect::from_min_max(egui::pos2(place.left() + pad, under_head + pad), egui::pos2(place.right() - pad, foot_top));
        if at.is_positive() {
            let mut body = ui.new_child(UiBuilder::new().id_salt(&boards.body.board).max_rect(at));
            let area = egui::ScrollArea::vertical().auto_shrink([false, false]).show(&mut body, |ui| {
                let this = boards.body.show(ui, values);
                said = said.take().or(this);
            });
            whole += area.content_size.y + pad;
        }
    } else if boards.foot.is_empty() && boards.head.last().is_some_and(|line| !line.whole) {
        whole += pad;
    }
    seen.keep(name, whole);
    said
}


#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"{"form":"t","root":{"down":[{"size":"rest","place":{"across":[{"size":"editorial.shell.left_ratio","place":{"panel":"a"}},{"size":"rest","place":{"panel":"b"}}]}},{"size":"content","place":{"panel":"c"}}]},
        "panels":{"a":{"title":"common.save"},"b":{"title":"common.save"},"c":{"title":"common.save","head":[{"rows":[{"is":"rule"}]}],"foot":[{"whole":true,"rows":[{"is":"bar","cells":[{"size":"rest"},{"size":"content","rows":[{"is":"buttons","items":[{"text":"common.save","code":"go"}]}]}]}]}]}}}"#;

    #[test]
    fn the_room_is_split_as_the_file_says_and_a_panel_is_as_high_as_its_content() {
        let (ctx, mut form, mut values) = (egui::Context::default(), BoardForm::read(FILE), Values::default());
        for _ in 0..3 {
            let _ = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| form.show(ui, &mut values));
            });
        }
        let room = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1000.0 + qnc_style::size("float.gap"), 700.0));
        let mut places = Vec::new();
        form.lay(&form.root, room, &values, &mut places);
        let place = |name: &str| places.iter().find(|(place, _)| place == name).unwrap().1;
        assert!((place("a").width() / 1000.0 - qnc_style::size("editorial.shell.left_ratio")).abs() < 0.001);
        assert_eq!(place("b").right(), room.right());
        let (above, under) = (place("a"), place("c"));
        assert!(under.height() > 28.0 && under.height() < 100.0, "{under:?}");
        assert!((under.bottom() - room.bottom()).abs() < 0.01 && above.bottom() < under.top());
    }

    #[test]
    #[should_panic(expected = "every panel stands in one place")]
    fn a_panel_without_a_place_is_an_error() {
        BoardForm::read(r#"{"form":"t","root":{"panel":"a"},"panels":{"a":{"title":"x"},"b":{"title":"x"}}}"#);
    }
}
