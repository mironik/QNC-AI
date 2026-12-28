//! What the resources show here: test pictures, a test sound and test words, all made in this file.

use eframe::egui::{load::SizedTexture, ColorImage, Context, TextureHandle, TextureOptions};
use qnc_ui_board::{AxisMark, Change, Dot, Entry, MarkKind, Part, Tone, Value, Values};
use qnc_wizard_text::text;

const CLIPS: usize = 4;
const STRIP: usize = 13;

/// The test pictures; they live as long as the form.
pub struct Pictures(Vec<TextureHandle>);

impl Pictures {
    pub fn new(ctx: &Context) -> Self {
        Self((0..CLIPS).map(|clip| ctx.load_texture(format!("qnc-test-picture-{clip}"), bars(clip), TextureOptions::LINEAR)).collect())
    }

    pub fn of(&self, clip: usize) -> SizedTexture {
        SizedTexture::from_handle(&self.0[clip % self.0.len()])
    }
}

/// The bars of a test card with a grey ramp under them.
fn bars(clip: usize) -> ColorImage {
    const BARS: [[u8; 3]; 7] = [[190, 190, 190], [190, 190, 0], [0, 190, 190], [0, 190, 0], [190, 0, 190], [190, 0, 0], [0, 0, 190]];
    let (wide, high) = (320, 180);
    let mut pixels = Vec::with_capacity(wide * high * 3);
    for at in 0..wide * high {
        let (x, y) = (at % wide, at / wide);
        pixels.extend(if y * 4 < high * 3 { BARS[(x * BARS.len() / wide + clip) % BARS.len()] } else { [(x * 255 / wide) as u8; 3] });
    }
    ColorImage::from_rgb([wide, high], &pixels)
}

/// As loud as speech is: words, and quiet between the sentences.
pub fn sound(loud: f32) -> Vec<f32> {
    (0..2000)
        .map(|at| {
            let second = at as f32 / 50.0;
            let word = (second * 7.3).sin().abs() * (0.6 + 0.4 * (second * 2.9).sin());
            if (second * 0.7).sin() > -0.75 { (0.03 + 0.55 * word) * loud } else { 0.004 }
        })
        .collect()
}

fn part(code: usize, from: f32, to: f32, words: &str, step: Option<usize>) -> Part {
    Part { code: code.to_string(), from, to, words: words.into(), step, ..Default::default() }
}

fn said(tone: Tone, code: &str, lines: &[String]) -> Entry {
    Entry { code: code.into(), lines: lines.iter().map(|line| (tone, line.clone())).collect(), ..Default::default() }
}

pub fn values(pictures: &Pictures, shown: &mut Values) {
    let speech = text("resources.speech");
    let sentences: Vec<&str> = speech.split_inclusive('.').map(str::trim).filter(|sentence| !sentence.is_empty()).collect();

    // The clips: ready, on its way, failed, not to be had.
    let states = [[Dot::Ready, Dot::Ready], [Dot::Ready, Dot::Waiting], [Dot::Ready, Dot::Failed], [Dot::Waiting, Dot::Waiting]];
    let clips = states.iter().enumerate().map(|(clip, dots)| Entry {
        picture: Some(pictures.of(clip)),
        dots: dots.to_vec(),
        on: clip == 1,
        off: clip == 3,
        ..said(Tone::Plain, &clip.to_string(), &[format!("Test {}.MXF", 3901 + clip), format!("00:{}", 40 + clip)])
    });
    shown.list("clips", clips.collect());
    shown.say("clip", "0");
    shown.set("picture", Value::Picture(pictures.of(0)));
    shown.say("time", "10:00:05:22");
    shown.say("length", "00:00:28:00");

    // The axis: a clip in slots with their covers, its sound, its words, its marks.
    shown.set("strip", Value::Pictures((0..STRIP).map(|_| pictures.of(0)).collect()));
    shown.set("sound_1", Value::Sound(sound(1.0)));
    shown.set("sound_2", Value::Sound(sound(0.3)));
    shown.set("level_2", Value::Line(vec![(0.0, 0.8), (0.3, 0.8), (0.4, 0.45), (0.7, 0.45), (0.8, 0.8), (1.0, 0.8)]));
    let mut covers: Vec<Part> = [(0.0, 0.1, "2:05", Some(0)), (0.1, 0.27, "4:10", Some(1)), (0.27, 0.45, "", None), (0.45, 0.68, "5:15", Some(2)), (0.68, 0.84, "7:00", Some(3)), (0.84, 1.0, "9:20", Some(4))]
        .iter()
        .enumerate()
        .map(|(code, (from, to, words, step))| part(code, *from, *to, words, *step))
        .collect();
    covers[1].chosen = true;
    shown.set("covers", Value::Parts(covers));
    let words: Vec<&str> = sentences[0].split_whitespace().collect();
    let each = 1.0 / words.len() as f32;
    shown.set("words", Value::Parts(words.iter().enumerate().map(|(at, word)| part(at, each * at as f32, each * (at + 1) as f32, word, None)).collect()));
    let mark = |code: &str, at: f32, kind| AxisMark { code: code.into(), at, kind, chosen: false, taken: code == "out" };
    shown.set("marks", Value::Marks(vec![mark("in", 0.1, MarkKind::In), mark("joint", 0.45, MarkKind::Joint), mark("out", 0.84, MarkKind::Out)]));
    shown.set("within", Value::Within(0.1, 0.84));
    shown.set("playhead", Value::Share(0.33));
    shown.set("loud", Value::Share(0.9));
    shown.set("quiet", Value::Share(0.55));

    // The story in two rows and the zoom of one slot.
    shown.set("strip_2", Value::Pictures((0..STRIP).map(|_| pictures.of(2)).collect()));
    shown.set("covers_2", Value::Parts(vec![part(0, 0.0, 0.3, "", None), part(1, 0.3, 0.62, "6:10", Some(2)), part(2, 0.62, 1.0, "3:20", Some(1))]));
    let joints = |at: &[f32]| Value::Marks(at.iter().enumerate().map(|(code, at)| AxisMark { code: code.to_string(), at: *at, kind: MarkKind::Joint, chosen: false, taken: false }).collect());
    shown.set("joints_1", joints(&[0.1, 0.27, 0.45, 0.68, 0.84]));
    shown.set("joints_2", joints(&[0.3, 0.62]));
    shown.set("row_1", Value::Share(0.2));
    shown.set("zoom_slot", Value::Parts(vec![part(0, 0.0, 1.0, "4:10", Some(1))]));
    shown.set("zoom_head", Value::Share(0.5));
    shown.set("picture_player", Value::Picture(pictures.of(1)));
    shown.set("picture_out", Value::Picture(pictures.of(2)));
    shown.turn("in_taken", true);
    shown.say("clip_name", "Test 3901.MXF");
    shown.say("marked", "00:00:12:10");
    shown.say("story_time", "00:00:05:15");
    shown.say("pool_tab", "all");
    shown.say("kind", "vo");
    shown.say("off_text", sentences[1]);

    // What was said: the first sentence marked, a word at the playhead, one word added and one gone.
    let mut number = 0;
    let spoken = sentences.iter().enumerate().map(|(line, sentence)| {
        let words = sentence.split_whitespace().enumerate().map(|(at, word)| {
            number += 1;
            let change = match (line, at) {
                (2, 1) => Change::Added,
                (2, 2) => Change::Gone,
                _ => Change::None,
            };
            Part { chosen: line == 0, change, ..part(number, 0.0, 0.0, word, None) }
        });
        words.collect()
    });
    let spoken: Vec<Vec<Part>> = spoken.collect();
    let now = spoken.get(1).and_then(|line| line.get(1)).map_or(String::new(), |word| word.code.clone());
    shown.say("word", now);
    shown.set("spoken", Value::Sentences(spoken));

    let time = |from: u32| format!("10:00:{from:02}:00 - 10:00:{:02}:00", from + 9);
    shown.list("blocks", (0..3).map(|at| said(Tone::Plain, &at.to_string(), &[text(["story.kind.vo", "story.kind.sot", "story.kind.vo"][at]), "0:09".into(), time(10 * at as u32), sentences[at].into()])).collect());
    shown.say("block", "0");

    let tag = |code: &str, tone, words: &str, count: &str| Entry { count: count.into(), ..said(tone, code, &[text(words)]) };
    shown.list("tags", vec![tag("a", Tone::Plain, "resources.first", "12"), tag("b", Tone::Plain, "resources.second", "7"), tag("c", Tone::Muted, "resources.third", "0"), tag("d", Tone::Done, "resources.ready", ""), tag("e", Tone::Error, "resources.error", "")]);
    shown.say("tag", "a");
    let row = |code: &str, words: &str, time: &str| said(Tone::Plain, code, &[text(words), time.into(), "QNC".into()]);
    shown.list("table", vec![row("a", "resources.first", "10:02"), row("b", "resources.second", "10:05"), row("c", "resources.third", "10:11")]);
    shown.say("table_row", "b");
    tree(shown, true);
    shown.say("folder", "b");
    shown.list("names", vec![said(Tone::Plain, "0", &[text("resources.first")]), said(Tone::Plain, "1", &[text("resources.second")])]);
    shown.set("slide", Value::Share(0.4));
    shown.say("number", "14");
    shown.say("key", "Ctrl+I");
}

pub fn tree(shown: &mut Values, open: bool) {
    let folder = |code: &str, words: &str, depth, open| Entry { depth, open, ..said(Tone::Plain, code, &[text(words)]) };
    let mut all = vec![folder("a", "resources.first", 0, Some(open))];
    if open {
        all.push(folder("b", "resources.second", 1, None));
        all.push(folder("c", "resources.third", 1, Some(false)));
    }
    shown.list("tree", all);
}
