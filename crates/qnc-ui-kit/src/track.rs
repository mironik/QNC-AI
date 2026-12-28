//! Tracks one under the other on the same axis of time: pictures, sound, the parts of a program, words,
//! and over them the marks and the playhead. Everything stands at a share of the axis (0 to 1); what the
//! share means (a clip, a story, one shot) only the caller knows.

use eframe::egui::{self, load::SizedTexture, pos2, Color32, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::common::{colour, control_corner, thin, veil};

/// What was done to a word of a text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Change {
    #[default]
    None,
    Added,
    Gone,
}

/// A part of an axis from one share to another; a mark is a part with no length.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Part {
    pub code: String,
    pub from: f32,
    pub to: f32,
    pub words: String,
    /// Which step of the lengths of the style it is; none is a plain part (an empty slot, a word).
    pub step: Option<usize>,
    pub chosen: bool,
    /// In the hand of the user: moved by the next move.
    pub taken: bool,
    pub change: Change,
}

/// What a mark says by its shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkKind {
    In,
    Out,
    /// Where two parts meet.
    Joint,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AxisMark {
    pub code: String,
    pub at: f32,
    pub kind: MarkKind,
    pub chosen: bool,
    pub taken: bool,
}

pub enum Track<'a> {
    /// The pictures, and the parts of them already used, lightly grey.
    Pictures(&'a [SizedTexture], &'a [Part]),
    /// The peaks (0 to 1), and the line of the level by its points (share of the axis, height).
    Sound(&'a [f32], &'a [(f32, f32)]),
    Parts(&'a [Part]),
    Words(&'a [Part]),
}

#[derive(Debug, Clone, PartialEq)]
pub enum AxisPress {
    /// A place on the axis.
    At(f32),
    /// The part of the track with this number.
    Part(usize, String),
    Mark(String),
}

fn at(track: Rect, share: f32) -> f32 {
    egui::lerp(track.x_range(), share.clamp(0.0, 1.0))
}

/// The tracks with their names at the left; `within` is the part in use, the rest is darker.
pub fn axis(ui: &mut Ui, id: egui::Id, tracks: &[(&str, Track<'_>)], marks: &[AxisMark], within: Option<(f32, f32)>, playhead: Option<f32>) -> Option<AxisPress> {
    // The tracks lie on each other; a line keeps the sound off the picture.
    let gap = |at: usize| {
        let picture = |at: usize| matches!(tracks.get(at), Some((_, Track::Pictures(..))));
        if at + 1 < tracks.len() && (picture(at) || picture(at + 1)) { qnc_style::size("timeline.lane_line") } else { qnc_style::size("line.thin") }
    };
    let height = |track: &Track<'_>| match track {
        Track::Pictures(..) => qnc_style::size("timeline.video_height"),
        Track::Sound(..) => qnc_style::size("timeline.audio_height"),
        Track::Parts(_) | Track::Words(_) => qnc_style::size("timeline.cover_strip"),
    };
    let tall: f32 = tracks.iter().enumerate().map(|(at, (_, track))| height(track) + gap(at)).sum::<f32>();
    let (whole, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), tall.max(0.0)), Sense::hover());
    let field = Rect::from_min_max(pos2(whole.left() + qnc_style::size("timeline.label_width"), whole.top()), whole.max);
    let ground = ui.interact(field, id, Sense::click_and_drag());
    let mut said = None;
    if ground.clicked() || ground.dragged_by(egui::PointerButton::Primary) {
        said = ground.interact_pointer_pos().map(|pointer| AxisPress::At(((pointer.x - field.left()) / field.width()).clamp(0.0, 1.0)));
    }
    let mut top = whole.top();
    for (number, (name, track)) in tracks.iter().enumerate() {
        let row = Rect::from_min_size(pos2(field.left(), top), Vec2::new(field.width(), height(track)));
        top = row.bottom() + gap(number);
        paint_name(ui, Rect::from_min_max(pos2(whole.left(), row.top()), row.left_bottom()), name, matches!(track, Track::Sound(..)));
        match track {
            Track::Pictures(pictures, used) => {
                paint_pictures(ui, row, pictures);
                for part in *used {
                    ui.painter().rect_filled(Rect::from_x_y_ranges(at(row, part.from)..=at(row, part.to), row.y_range()), 0.0, veil("timeline.used"));
                }
            }
            Track::Sound(peaks, level) => paint_sound(ui, row, peaks, level),
            Track::Parts(parts) => {
                ui.painter().rect_filled(row, 0.0, colour("media.lane"));
                for part in *parts {
                    let place = Rect::from_x_y_ranges(at(row, part.from)..=at(row, part.to), row.y_range());
                    let press = ui.interact(place, id.with((number, &part.code)), Sense::click());
                    paint_part(ui, place, part, press.hovered());
                    if press.clicked() {
                        said = Some(AxisPress::Part(number, part.code.clone()));
                    }
                }
            }
            Track::Words(words) => {
                for word in *words {
                    let place = Rect::from_x_y_ranges(at(row, word.from)..=at(row, word.to), row.y_range());
                    let press = ui.interact(place, id.with((number, &word.code)), Sense::click());
                    let ink = colour(if word.chosen || press.hovered() { "text" } else { "muted" });
                    ui.painter().vline(place.left(), row.y_range(), thin("border"));
                    let room = ui.painter_at(place.intersect(ui.clip_rect()));
                    room.text(place.left_center() + Vec2::new(qnc_style::size("space.thin"), 0.0), egui::Align2::LEFT_CENTER, &word.words, crate::common::letters(), ink);
                    if press.clicked() {
                        said = Some(AxisPress::Part(number, word.code.clone()));
                    }
                }
            }
        }
    }
    if let Some((from, to)) = within {
        let dark = veil("timeline.in_out_dim");
        ui.painter().rect_filled(Rect::from_min_max(field.min, pos2(at(field, from), field.bottom())), 0.0, dark);
        ui.painter().rect_filled(Rect::from_min_max(pos2(at(field, to), field.top()), field.max), 0.0, dark);
    }
    for mark in marks {
        if paint_mark(ui, field, id, mark) {
            said = Some(AxisPress::Mark(mark.code.clone()));
        }
    }
    if let Some(playhead) = playhead {
        ui.painter().vline(at(field, playhead), field.y_range(), Stroke::new(qnc_style::size("timeline.playhead"), colour("text")));
    }
    said
}

/// The name of a track in the middle of its place; the one of a sound stands in a frame.
fn paint_name(ui: &Ui, place: Rect, name: &str, framed: bool) {
    let place = place.shrink2(Vec2::new(qnc_style::size("space.thin"), 0.0));
    let letters = crate::common::letters();
    if framed {
        let frame = place.shrink2(Vec2::new(0.0, qnc_style::size("line.medium")));
        ui.painter().rect_stroke(frame, qnc_style::size("line.strong"), thin("muted"), StrokeKind::Inside);
    }
    ui.painter().text(place.center(), egui::Align2::CENTER_CENTER, name, letters, colour("muted"));
}

/// Pictures one beside the other over the whole track, each filling its place.
fn paint_pictures(ui: &Ui, row: Rect, pictures: &[SizedTexture]) {
    ui.painter().rect_filled(row, 0.0, colour("field"));
    let each = row.width() / pictures.len().max(1) as f32;
    for (number, shown) in pictures.iter().enumerate() {
        let place = Rect::from_min_size(pos2(row.left() + each * number as f32, row.top()), Vec2::new(each, row.height()));
        // As much of the picture as its place is shaped, from its middle.
        let (wide, tall) = (place.width() / shown.size.x, place.height() / shown.size.y);
        let seen = Vec2::new((wide / tall).min(1.0), (tall / wide).min(1.0));
        ui.painter().image(shown.id, place, Rect::from_center_size(pos2(0.5, 0.5), seen), Color32::WHITE);
    }
}

fn paint_sound(ui: &Ui, row: Rect, peaks: &[f32], level: &[(f32, f32)]) {
    ui.painter().rect_filled(row, 0.0, colour("media.lane"));
    let loud = [meter_ink(1), meter_ink(2)];
    qnc_wave_view::paint_wave_shape(ui.painter(), row, peaks, 1.0, colour("media.wave"), qnc_wave_view::WaveShape::Amplitude, loud);
    if !level.is_empty() {
        let points: Vec<_> = level.iter().map(|(share, high)| pos2(at(row, *share), egui::lerp(row.bottom()..=row.top(), high.clamp(0.0, 1.0)))).collect();
        let line = Stroke::new(qnc_style::size("line.medium"), colour("media.timeline_focus"));
        for point in &points {
            ui.painter().circle_filled(*point, qnc_style::size("line.heavy"), line.color);
        }
        ui.painter().line(points, line);
    }
}

/// The colour of a length by its step; a plain part is quiet.
fn paint_part(ui: &Ui, place: Rect, part: &Part, hovered: bool) {
    let inner = place.shrink2(Vec2::new(qnc_style::size("line.faint"), 0.0));
    let ink = part.step.map_or(colour("raised"), step_ink);
    let strength = qnc_style::size(if part.step.is_none() || part.chosen || hovered || part.taken { "timeline.fill_chosen" } else { "timeline.fill_plain" });
    ui.painter().rect_filled(inner, control_corner(), ink.gamma_multiply(strength));
    let rim = if part.taken {
        crate::common::strong("timeline.cut")
    } else if part.chosen {
        crate::common::strong("text")
    } else {
        thin(if hovered { "accent" } else { "border" })
    };
    ui.painter().rect_stroke(inner, control_corner(), rim, StrokeKind::Inside);
    // Dark letters on the colours, light ones on the quiet part.
    let letters = colour(if part.step.is_some() { "bg" } else { "text" });
    ui.painter_at(inner.intersect(ui.clip_rect())).text(inner.center(), egui::Align2::CENTER_CENTER, &part.words, crate::common::letters(), letters);
}

fn step_ink(step: usize) -> Color32 {
    let steps = qnc_style::part("editorial.cover_lengths");
    let step = steps.as_array().and_then(|steps| steps.get(step.min(steps.len().saturating_sub(1)))).map(|step| &step["rgb"]);
    crate::common::ink_of(step.unwrap_or(&Default::default()))
}

fn meter_ink(zone: usize) -> Color32 {
    crate::common::ink_of(&qnc_style::part("colors.media.meter")[zone])
}

/// A mark over every track: IN and OUT open to their inside, a joint is a line with its sign on top.
/// Taken it is red.
fn paint_mark(ui: &mut Ui, field: Rect, id: egui::Id, mark: &AxisMark) -> bool {
    let x = at(field, mark.at);
    let reach = qnc_style::size("space.wide");
    let press = ui.interact(Rect::from_x_y_ranges(x - reach / 2.0..=x + reach / 2.0, field.y_range()), id.with(("mark", &mark.code)), Sense::click());
    let lit = mark.chosen || press.hovered();
    let ink = colour(if mark.taken { "timeline.cut" } else if lit { "text" } else { "accent" });
    let line = Stroke::new(qnc_style::size(if mark.taken || lit { "line.heavy" } else { "line.strong" }), ink);
    ui.painter().vline(x, field.y_range(), line);
    let foot = qnc_style::size("space.normal");
    match mark.kind {
        MarkKind::In | MarkKind::Out => {
            let to = if mark.kind == MarkKind::In { x + foot } else { x - foot };
            for y in [field.top() + line.width / 2.0, field.bottom() - line.width / 2.0] {
                ui.painter().hline(x.min(to)..=x.max(to), y, line);
            }
        }
        MarkKind::Joint => {
            ui.painter().add(egui::Shape::convex_polygon(vec![pos2(x - foot / 2.0, field.top()), pos2(x + foot / 2.0, field.top()), pos2(x, field.top() + foot)], ink, Stroke::NONE));
        }
    }
    press.on_hover_cursor(egui::CursorIcon::ResizeHorizontal).clicked()
}

/// The meters of the sounds, one under the other in the height of a button: the name, then in a thin frame how loud (0 to 1)
/// in the zones of the style, quiet, loud and too loud.
pub fn meters(ui: &mut Ui, sounds: &[(&str, f32)]) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), qnc_style::size("level_bar.height")), Sense::hover());
    let gap = qnc_style::size("level_bar.lane_gap");
    let tall = (rect.height() - gap * sounds.len().saturating_sub(1) as f32) / sounds.len().max(1) as f32;
    // The zones on the scale of the wave: up to -9 dBFS, up to -1 dBFS, over it.
    let height = |peak: f32| qnc_wave_view::height_of(peak, qnc_wave_view::WaveShape::Amplitude);
    let edges = [0.0, height(10f32.powf(-9.0 / 20.0)), height(10f32.powf(-1.0 / 20.0)), 1.0];
    for (nth, (name, level)) in sounds.iter().enumerate() {
        let row = Rect::from_min_size(pos2(rect.left(), rect.top() + (tall + gap) * nth as f32), Vec2::new(rect.width(), tall));
        let letters = crate::common::letters();
        ui.painter().text(row.left_center(), egui::Align2::LEFT_CENTER, *name, letters, colour("muted"));
        let bar = Rect::from_min_max(pos2(row.left() + qnc_style::size("level_bar.label_width"), row.top()), row.max);
        ui.painter().rect_filled(bar, 0.0, colour("bg"));
        let full = level.clamp(0.0, 1.0);
        for zone in 0..3 {
            let (from, to) = (edges[zone].min(full), edges[zone + 1].min(full));
            if to > from {
                ui.painter().rect_filled(Rect::from_x_y_ranges(at(bar, from)..=at(bar, to), bar.y_range()), 0.0, meter_ink(zone));
            }
        }
        ui.painter().rect_stroke(bar, 0.0, thin("border"), StrokeKind::Inside);
    }
}
