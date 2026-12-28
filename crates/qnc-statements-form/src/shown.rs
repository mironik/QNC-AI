//! What the form shows of the desk: only values by their names, no look.

use qnc_resources_form::samples::{sound, Pictures};
use qnc_ui_board::{AxisMark, Dot, Entry, MarkKind, Part, Tone, Value, Values};
use qnc_wizard_text::text;

use crate::desk::{first, inside, Desk, Word, CLIPS, FPS, LENGTH, SHOTS, SILENT, STARTS};

const STRIP: usize = 13;

fn name(clip: usize) -> String {
    format!("Test {}.MXF", 3901 + clip)
}

fn timecode(seconds: f32) -> String {
    clock(STARTS as u64 * FPS as u64 + (seconds * FPS).round() as u64)
}

fn clock(frames: u64) -> String {
    let (seconds, frames) = (frames / FPS as u64, frames % FPS as u64);
    format!("{:02}:{:02}:{:02}:{frames:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
}

fn long(seconds: f32) -> String {
    let seconds = seconds.round() as u32;
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn plain(code: String, lines: &[String]) -> Entry {
    Entry { code, lines: lines.iter().map(|line| (Tone::Plain, line.clone())).collect(), ..Default::default() }
}

pub fn put(desk: &Desk, pictures: &Pictures, values: &mut Values) {
    first(values);
    let marked = desk.marked();

    let said_only = values.text("pool_tab") == "said";
    let clips = (0..CLIPS).filter(|clip| !said_only || !SILENT.contains(clip));
    values.list("clips", clips.map(|clip| Entry { picture: Some(pictures.of(clip)), dots: vec![Dot::Ready, if clip == 5 { Dot::Waiting } else { Dot::Ready }], on: desk.ticked.contains(&clip), ..plain(clip.to_string(), &[name(clip), long(LENGTH)]) }).collect());
    values.say("clip", desk.clip.to_string());
    values.say("clip_name", name(desk.clip));
    values.say("clip_starts", timecode(0.0));
    values.say("clip_ends", timecode(LENGTH));

    values.set("picture", Value::Picture(pictures.of(desk.clip)));
    values.say("time", timecode(desk.playhead));
    values.say("marked", marked.map_or(String::new(), |(from, to)| clock(((to - from) * FPS).round() as u64)));
    values.turn("monitor_is_auto", !values.is_on("monitor_is_on"));

    // The words said: what is between the marks is chosen, one is at the playhead.
    let sound_shown = values.text("ai_tab") == "sound";
    values.turn("sound_shown", sound_shown);
    values.turn("shots_shown", !sound_shown);
    let silent = SILENT.contains(&desk.clip);
    let mut number = 0;
    let sentences = desk.sentences.iter().filter(|_| !silent).map(|sentence| {
        let words = sentence.iter().map(|word| {
            number += 1;
            Part { code: (number - 1).to_string(), words: word.text.clone(), chosen: marked.is_some_and(|within| inside(word, within)), ..Default::default() }
        });
        words.collect()
    });
    values.set("spoken", Value::Sentences(sentences.collect()));
    values.say("word", desk.now().filter(|_| !silent).map_or(String::new(), |word| word.to_string()));
    values.list("shots", SHOTS.iter().enumerate().map(|(at, (kind, from, to))| plain(at.to_string(), &[text(kind), timecode(*from), long(to - from)])).collect());
    let hint = match (marked, desk.waits_for_last()) {
        (_, true) => "statements.press_last",
        (Some(_), _) => "statements.marked",
        _ => "statements.press_first",
    };
    values.say("hint", text(hint));

    // The newest statement is on top.
    let statements = desk.statements.iter().rev().map(|statement| {
        let length: f32 = statement.parts.iter().map(|part| part.to - part.from).sum();
        let parts = if statement.parts.len() > 1 { format!(" ({})", statement.parts.len()) } else { String::new() };
        Entry { picture: Some(pictures.of(statement.parts[0].clip)), ..plain(statement.id.to_string(), &[format!("{}{parts}", statement.name), long(length)]) }
    });
    values.list("statements", statements.collect());
    values.turn("has_statements", !desk.statements.is_empty());
    values.say("statement", desk.chosen.map_or(String::new(), |chosen| chosen.to_string()));

    let parts = desk.statements.iter().find(|statement| Some(statement.id) == desk.chosen).map_or(&[][..], |statement| &statement.parts);
    let rows = parts.iter().enumerate().map(|(at, part)| {
        let joint = if at == 0 { String::new() } else { text(part.joint) };
        plain(at.to_string(), &[(at + 1).to_string(), long(part.to - part.from), joint])
    });
    values.list("parts", rows.collect());
    values.say("part", desk.part.to_string());
    values.turn("composite", parts.len() > 1);

    let share = |seconds: f32| seconds / LENGTH;
    values.set("playhead", Value::Share(share(desk.playhead)));
    values.set("strip", Value::Pictures((0..STRIP).map(|_| pictures.of(desk.clip)).collect()));
    values.set("sound_1", Value::Sound(sound(1.0)));
    values.set("sound_2", Value::Sound(sound(0.3)));
    values.set("loud_1", Value::Share(0.86));
    values.set("loud_2", Value::Share(0.55));
    values.set("marks", marks(desk, share));
    values.set("within", marked.map_or(Value::On(false), |(from, to)| Value::Within(share(from), share(to))));
    // The parts of the clip that are already in a statement.
    let used = desk.statements.iter().flat_map(|statement| statement.parts.iter().map(move |part| (statement, part))).filter(|(_, part)| part.clip == desk.clip);
    let used: Vec<Part> = used.map(|(statement, part)| Part { code: statement.id.to_string(), from: share(part.from), to: share(part.to), words: statement.name.clone(), chosen: desk.chosen == Some(statement.id), ..Default::default() }).collect();
    values.set("used", Value::Parts(used));

    // A statement shown as it is has nothing new to add.
    let same = marked.is_some_and(|(from, to)| desk.statements.iter().any(|statement| Some(statement.id) == desk.chosen && statement.parts.iter().any(|part| part.is(desk.clip, (from, to)))));
    values.turn("marked_new", marked.is_some() && !same);
    values.turn("part_ready", marked.is_some() && !same && desk.chosen.is_some());
    zoom(desk, silent, values);
}

fn marks(desk: &Desk, share: impl Fn(f32) -> f32) -> Value {
    let mark = |code: &str, at: Option<f32>, kind| at.map(|at| AxisMark { code: code.into(), at: share(at), kind, chosen: false, taken: desk.taken == Some(code) });
    Value::Marks([mark("in", desk.mark_in, MarkKind::In), mark("out", desk.mark_out, MarkKind::Out)].into_iter().flatten().collect())
}

/// The zoom: the same clip, closer.
fn zoom(desk: &Desk, silent: bool, values: &mut Values) {
    let (Some((starts, ends)), Some((from, to))) = (desk.zoomed(), desk.marked()) else { return };
    let share = |seconds: f32| ((seconds - starts) / (ends - starts)).clamp(0.0, 1.0);
    values.say("time_in", timecode(from));
    values.say("time_out", timecode(to));
    for (name, on) in [("in_taken", desk.taken == Some("in")), ("out_taken", desk.taken == Some("out")), ("player_on", desk.taken.is_none()), ("mark_taken", desk.taken.is_some())] {
        values.turn(name, on);
    }
    values.set("zoom_head", Value::Share(share(desk.playhead)));
    values.set("zoom_marks", marks(desk, share));
    values.set("zoom_within", Value::Within(share(from), share(to)));
    let words = desk.words().into_iter().filter(|word: &&Word| !silent && word.to > starts && word.from < ends);
    values.set("zoom_words", Value::Parts(words.enumerate().map(|(at, word)| Part { code: at.to_string(), from: share(word.from), to: share(word.to), words: word.text.clone(), ..Default::default() }).collect()));
    // The part of the sound that is shown.
    for (name, loud) in [("zoom_sound_1", 1.0), ("zoom_sound_2", 0.3)] {
        let whole = sound(loud);
        let at = |seconds: f32| (seconds / LENGTH * whole.len() as f32) as usize;
        values.set(name, Value::Sound(whole[at(starts)..at(ends).max(at(starts) + 1).min(whole.len())].to_vec()));
    }
}
