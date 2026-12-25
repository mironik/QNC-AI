//! The story as a Final Cut Pro 7 XML sequence (`xmeml` version 5; user 2026-10-24: Export to
//! XML, read by Premiere, Resolve and Avid tools), so that the edit can go on in another program.
//! From the layers of the story, never from the flat playlist of the player (user 2026-12-25):
//! every picture and sound track of the story is a track here, its clips whole. The picture of a
//! segment lies on V1 under its covers on V2 too. Every clip
//! is one file, the camera original at its path on this computer, with its start timecode. It
//! reads and writes no file; it only makes the text.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use qnc_program_playlist::{LayerClip, ProgramLayers};

pub const MODULE_ID: &str = "qnc.module.fcp7-xml";

/// A clip's file: its original on this computer.
#[derive(Debug, Clone, PartialEq)]
pub struct ClipFile {
    pub name: String,
    pub path: std::path::PathBuf,
    /// Length in story frames.
    pub duration_frames: i64,
    /// The timecode of its first frame in story frames, when it has one.
    pub timecode_start: Option<i64>,
    pub width: u32,
    pub height: u32,
    pub audio_channels: u16,
    /// The sample rate of its sound, 0 when the record does not say.
    pub audio_sample_rate: u32,
}

/// A track holds one clip item at a time (FCP7 XML; Resolve and Edius drop or refuse overlapping
/// items). Where the next piece starts under the last one (a J or an L) the
/// last is cut where the next starts: a clean cut, no transition (Edius played no sound in an
/// item after a cross fade, 2026-10-25).
fn without_overlaps(mut pieces: Vec<LayerClip>) -> Vec<LayerClip> {
    pieces.sort_by_key(|piece| piece.record.0);
    for index in 1..pieces.len() {
        let next_start = pieces[index].record.0;
        let last = &mut pieces[index - 1];
        let overlap = last.record.1 - next_start;
        if overlap <= 0 {
            continue;
        }
        let kept = (next_start - last.record.0).max(1);
        let cut = last.record.0 + kept;
        last.source.1 -= last.record.1 - cut;
        last.record.1 = cut;
        if cut != next_start {
            pieces[index].source.0 += cut - next_start;
            pieces[index].record.0 = cut;
        }
    }
    pieces
}

/// The text of the sequence `name` of the story, its clips' files by clip id.
/// `start_timecode` (HH:MM:SS:FF, the project's setting) is the timecode of the sequence's first
/// frame.
/// `sample_rate` is the project's sound.
pub fn sequence(
    name: &str,
    layers: &ProgramLayers,
    files: &BTreeMap<String, ClipFile>,
    start_timecode: &str,
    sample_rate: u32,
) -> Result<String, String> {
    let rate = rate(layers.timebase.fps_num, layers.timebase.fps_den);
    let start_frame = timecode_frame(start_timecode, rate_fps(&rate))?;
    let (width, height) = files.values().next().map_or((1920, 1080), |file| (file.width, file.height));
    let mut ids = BTreeMap::new();
    for (index, clip_id) in files.keys().enumerate() {
        ids.insert(clip_id.clone(), (format!("file-{}", index + 1), std::cell::Cell::new(false)));
    }
    let mut out = String::new();
    let mut item = 0usize;
    let w = &mut out;
    writeln!(w, "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE xmeml>\n<xmeml version=\"5\">").ok();
    writeln!(w, "<sequence id=\"sequence-1\">\n<name>{}</name>\n<duration>{}</duration>\n{rate}", escape(name), layers.duration_frames).ok();
    writeln!(w, "<timecode>{rate}<string>{start_timecode}</string><frame>{start_frame}</frame><displayformat>NDF</displayformat></timecode>").ok();
    writeln!(w, "<media>\n<video>\n<format><samplecharacteristics>{rate}<width>{width}</width><height>{height}</height></samplecharacteristics></format>").ok();
    for track in &layers.pictures {
        writeln!(w, "<track>").ok();
        for piece in track {
            item += 1;
            clip_item(w, item, piece, &rate, files, &ids, false)?;
        }
        writeln!(w, "</track>").ok();
    }
    writeln!(w, "</video>\n<audio>\n<numOutputChannels>2</numOutputChannels>").ok();
    writeln!(w, "<format><samplecharacteristics><depth>24</depth><samplerate>{sample_rate}</samplerate></samplecharacteristics></format>").ok();
    writeln!(w, "<outputs><group><index>1</index><numchannels>1</numchannels><downmix>0</downmix><channel><index>1</index></channel></group><group><index>2</index><numchannels>1</numchannels><downmix>0</downmix><channel><index>2</index></channel></group></outputs>").ok();
    for sound in &layers.sounds {
        let output = sound.output_channel + 1;
        writeln!(w, "<track>").ok();
        for piece in &without_overlaps(sound.clips.clone()) {
            item += 1;
            clip_item(w, item, piece, &rate, files, &ids, true)?;
        }
        writeln!(w, "<outputchannelindex>{output}</outputchannelindex>\n</track>").ok();
    }
    writeln!(w, "</audio>\n</media>\n</sequence>\n</xmeml>").ok();
    Ok(out)
}

fn clip_item(
    w: &mut String,
    item: usize,
    piece: &LayerClip,
    rate: &str,
    files: &BTreeMap<String, ClipFile>,
    ids: &BTreeMap<String, (String, std::cell::Cell<bool>)>,
    audio: bool,
) -> Result<(), String> {
    let file = files.get(&piece.clip_id).ok_or_else(|| format!("no file for clip {}", piece.clip_id))?;
    let (id, written) = ids.get(&piece.clip_id).ok_or("no file id")?;
    writeln!(w, "<clipitem id=\"clipitem-{item}\">\n<name>{}</name>\n<duration>{}</duration>\n{rate}", escape(&file.name), file.duration_frames).ok();
    writeln!(w, "<start>{}</start><end>{}</end><in>{}</in><out>{}</out>", piece.record.0, piece.record.1, piece.source.0, piece.source.1).ok();
    if written.replace(true) {
        writeln!(w, "<file id=\"{id}\"/>").ok();
    } else {
        file_element(w, id, file, rate);
    }
    if audio {
        writeln!(w, "<sourcetrack><mediatype>audio</mediatype><trackindex>{}</trackindex></sourcetrack>", piece.channel + 1).ok();
        // No level filter: Edius 2026-10-25 read the FCP7 level as something else (covers
        // silent) and applied none in dB; the level stays in the story and the MXF exports.
    }
    writeln!(w, "</clipitem>").ok();
    Ok(())
}

fn file_element(w: &mut String, id: &str, file: &ClipFile, rate: &str) {
    writeln!(w, "<file id=\"{id}\">\n<name>{}</name>\n<pathurl>{}</pathurl>\n{rate}\n<duration>{}</duration>", escape(&file.name), path_url(&file.path), file.duration_frames).ok();
    if let Some(start) = file.timecode_start {
        writeln!(w, "<timecode>{rate}<string>{}</string><frame>{start}</frame><displayformat>NDF</displayformat></timecode>", timecode(start, rate_fps(rate))).ok();
    }
    writeln!(w, "<media><video><samplecharacteristics>{rate}<width>{}</width><height>{}</height></samplecharacteristics></video>", file.width, file.height).ok();
    // One mono track per channel: a clip item's `trackindex` is the channel it plays.
    let characteristics = match file.audio_sample_rate {
        0 => String::new(),
        rate => format!("<samplecharacteristics><samplerate>{rate}</samplerate></samplecharacteristics>"),
    };
    for channel in 1..=file.audio_channels {
        writeln!(w, "<audio>{characteristics}<channelcount>1</channelcount><layout>mono</layout><audiochannel><sourcechannel>{channel}</sourcechannel><channellabel>discrete</channellabel></audiochannel></audio>").ok();
    }
    writeln!(w, "</media>\n</file>").ok();
}

/// `<rate>`: the whole frames per second and whether it is an NTSC rate.
fn rate(num: i64, den: i64) -> String {
    let ntsc = den == 1001;
    let timebase = (num as f64 / den.max(1) as f64).round() as i64;
    format!("<rate><timebase>{timebase}</timebase><ntsc>{}</ntsc></rate>", if ntsc { "TRUE" } else { "FALSE" })
}

/// The whole frames per second of a `<rate>` this file wrote (never a guessed rate).
fn rate_fps(rate: &str) -> i64 {
    rate.split("<timebase>")
        .nth(1)
        .and_then(|rest| rest.split('<').next())
        .and_then(|n| n.parse().ok())
        .expect("a <rate> written by rate()")
}

/// HH:MM:SS:FF of a frame (`qnc-source-timecode` holds the one rule).
fn timecode(frame: i64, fps: i64) -> String {
    qnc_source_timecode::format_frames(frame.max(0) as u64, fps.clamp(1, i64::from(u32::MAX)) as u32)
}

/// The frame of a timecode HH:MM:SS:FF at `fps` whole frames per second.
fn timecode_frame(text: &str, fps: i64) -> Result<i64, String> {
    qnc_source_timecode::parse_timecode(text, fps.clamp(1, i64::from(u32::MAX)) as u32)
        .map(|frame| frame as i64)
        .ok_or_else(|| format!("Not a timecode at {fps} frames per second: {text}"))
}

/// `file://localhost/` and the path with `/` and the characters a URL may not hold escaped.
fn path_url(path: &std::path::Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let text = text.strip_prefix("//?/").unwrap_or(&text);
    let mut url = String::from("file://localhost/");
    for byte in text.trim_start_matches('/').bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b':' | b'-' | b'_' | b'.' | b'~' => url.push(byte as char),
            other => url.push_str(&format!("%{other:02X}")),
        }
    }
    url
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use qnc_program_playlist::{FrameTimebase, SoundLayer};

    fn clip(id: &str, clip: &str, record: (i64, i64), source_in: i64, channel: u16) -> LayerClip {
        LayerClip { id: id.into(), clip_id: clip.into(), record, source: (source_in, source_in + record.1 - record.0), channel }
    }

    fn file(name: &str) -> ClipFile {
        ClipFile { name: name.into(), path: format!("D:/Clip/{name} 1.MXF").into(), duration_frames: 1000, timecode_start: Some(90_000), width: 1920, height: 1080, audio_channels: 4, audio_sample_rate: 48000 }
    }

    #[test]
    fn every_layer_is_a_track_and_a_segment_lies_whole_under_its_cover() {
        let layers = ProgramLayers {
            timebase: FrameTimebase { fps_num: 50, fps_den: 1 },
            duration_frames: 200,
            // A third picture and sound track are only more entries.
            pictures: vec![vec![clip("s", "a", (0, 150), 10, 0)], vec![clip("c", "b", (100, 150), 0, 0)], vec![clip("d", "b", (110, 120), 300, 0)]],
            sounds: vec![
                SoundLayer { output_channel: 0, clips: vec![clip("s", "a", (0, 150), 10, 1)] },
                SoundLayer { output_channel: 1, clips: vec![clip("c", "b", (100, 150), 0, 0)] },
                SoundLayer { output_channel: 1, clips: vec![clip("d", "b", (110, 120), 300, 2)] },
            ],
            media: BTreeMap::new(),
        };
        let files = BTreeMap::from([("a".to_string(), file("a")), ("b".to_string(), file("b"))]);
        let xml = sequence("Story & co", &layers, &files, "10:00:00:00", 48000).unwrap();
        assert!(xml.contains("<string>10:00:00:00</string><frame>1800000</frame>"), "the start timecode of the sequence");
        assert_eq!(xml.matches("<track>").count(), 6);
        assert_eq!(xml.matches("<clipitem ").count(), 6);
        let v1 = xml.split("<track>").nth(1).unwrap();
        assert!(v1.contains("<start>0</start><end>150</end><in>10</in><out>160</out>"), "the segment goes on under its cover: {v1}");
        assert_eq!(xml.matches("<outputchannelindex>2</outputchannelindex>").count(), 2, "A2 and A3 are heard on output 2");
        assert!(xml.contains("<trackindex>2</trackindex>"), "A1 is channel 2 of a");
        assert!(!xml.contains("audiolevels"), "no level filter");
        assert!(xml.contains("file://localhost/D:/Clip/a%201.MXF"));
        assert!(xml.contains("<string>00:30:00:00</string>"));
        assert!(xml.contains("Story &amp; co"));
        assert_eq!(xml.matches("<file id=\"file-1\">").count(), 1, "a file is written once");
    }

    /// Edius and Resolve 2026-10-25: two A2 items side by side under a crossfade; one channel
    /// track of a file that said it had one track of four. Then Edius: no transitions, clean cuts.
    #[test]
    fn sounds_over_each_other_are_a_clean_cut_and_every_channel_is_its_own_track() {
        let pieces = without_overlaps(vec![clip("b", "b", (182, 359), 31, 1), clip("a", "a", (0, 186), 54, 1)]);
        assert_eq!(pieces[0].record, (0, 182), "the last is cut where the next starts");
        assert_eq!(pieces[0].source, (54, 236));
        assert_eq!(pieces[1].record, (182, 359));

        let mut text = String::new();
        file_element(&mut text, "file-1", &file("a"), &rate(50, 1));
        assert_eq!(text.matches("<channelcount>1</channelcount>").count(), 4);
        assert!(text.contains("<samplerate>48000</samplerate></samplecharacteristics>"));
        assert!(text.contains("<sourcechannel>4</sourcechannel>"));
    }
}
