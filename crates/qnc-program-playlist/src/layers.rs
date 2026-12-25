//! The layers of an edited story, as the user sees and writes them (user 2026-12-25: the edit is
//! not kept flat; the flat playlist only makes the preview fast, and "the XML goes from the
//! layers"). Every track holds its clips whole: the picture of a segment is there under its
//! covers too, so another editing program can move or remove a cover and finds the segment
//! under it. A track is a list, so a further picture or sound track is one more entry.
//!
//! What only the preview does is not here: the project's own crossfade at a cut and the levels
//! are how the program is heard, not where its clips lie.

use std::collections::BTreeMap;

use crate::{
    build::{cover_available_record_end, cover_is_available},
    FrameTimebase, ProgramCoverInput, ProgramMediaResolver, ProgramPlaylistBuildInput, ProgramSegmentInput, ResolvedProgramMedia,
    PROGRAM_AUDIO_OUTPUT_A1, PROGRAM_AUDIO_OUTPUT_A2,
};

/// One clip on a track: program and source frames, both `[in, out)` and equally long.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerClip {
    /// The segment or cover it is of.
    pub id: String,
    pub clip_id: String,
    pub record: (i64, i64),
    pub source: (i64, i64),
    /// The source channel heard (zero based); 0 on a picture track.
    pub channel: u16,
}

/// A sound track and the program output it is heard on. Its clips may overlap where the user
/// carried a sound over a cut (a J or an L).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundLayer {
    pub output_channel: u16,
    pub clips: Vec<LayerClip>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramLayers {
    pub timebase: FrameTimebase,
    pub duration_frames: i64,
    /// Picture tracks from the bottom: V1 the segments, V2 the covers.
    pub pictures: Vec<Vec<LayerClip>>,
    /// A1 the segments, A2 the covers.
    pub sounds: Vec<SoundLayer>,
    /// The saved facts of every clip on a track, counted at the program's rate.
    pub media: BTreeMap<String, ResolvedProgramMedia>,
}

pub fn program_layers(input: &ProgramPlaylistBuildInput, resolver: &mut impl ProgramMediaResolver) -> Result<ProgramLayers, String> {
    let mut media = BTreeMap::new();
    let ids = input.segments.iter().flat_map(|segment| std::iter::once(&segment.clip_id).chain(segment.covers.iter().filter(|cover| cover.active).map(|cover| &cover.clip_id)));
    for id in ids {
        let id = id.trim();
        if !media.contains_key(id) {
            media.insert(id.to_string(), resolver.resolve(id)?);
        }
    }
    let covers = covers(input);
    let cover_sounds = cover_sounds(&covers, &media, input.duration_frames);
    let mut a2 = ton_sounds(&input.segments, &media, &cover_sounds);
    a2.extend(cover_sounds);
    a2.sort_by_key(|clip| clip.record);
    Ok(ProgramLayers {
        timebase: input.program_timebase,
        duration_frames: input.duration_frames,
        pictures: vec![segment_pictures(&input.segments, &media), covers.into_iter().map(|(clip, _)| clip).collect()],
        sounds: vec![
            SoundLayer { output_channel: PROGRAM_AUDIO_OUTPUT_A1, clips: segment_sounds(&input.segments, &media) },
            SoundLayer { output_channel: PROGRAM_AUDIO_OUTPUT_A2, clips: a2 },
        ],
        media,
    })
}

fn is_off(segment: &ProgramSegmentInput) -> bool {
    segment.kind.trim().eq_ignore_ascii_case("offovi")
}

/// `segment` over program frames `record`, which may go past its own IN or OUT.
fn part(segment: &ProgramSegmentInput, record: (i64, i64), channel: u16) -> LayerClip {
    let source = segment.source_range.source_in - segment.record_range.in_frame;
    LayerClip {
        id: segment.segment_id.clone(),
        clip_id: segment.clip_id.trim().to_string(),
        record,
        source: (record.0 + source, record.1 + source),
        channel,
    }
}

/// Source frames a clip has after the OUT of `segment`.
fn after_out(segment: &ProgramSegmentInput, media: &BTreeMap<String, ResolvedProgramMedia>) -> i64 {
    let length = media.get(segment.clip_id.trim()).map_or(0, |media| media.duration_frames);
    (length - segment.source_range.source_out).max(0)
}

/// V1: the picture of every segment, whole under its covers; an Off has none. The J and L of a
/// picture move the cut between two segments, as `picture_lead` plays them.
fn segment_pictures(segments: &[ProgramSegmentInput], media: &BTreeMap<String, ResolvedProgramMedia>) -> Vec<LayerClip> {
    let mut ranges: Vec<(i64, i64)> = segments.iter().map(|segment| (segment.record_range.in_frame, segment.record_range.out_frame)).collect();
    for index in 1..segments.len() {
        let (before, after) = (&segments[index - 1], &segments[index]);
        let join = after.record_range.in_frame;
        let room = before.record_range.frame_len().min(after.record_range.frame_len());
        let frames = |asked: i64, has: i64, off: bool| asked.min(room).min(if off { room } else { has }).max(0);
        let lead = frames(after.v_lead_frames, after.source_range.source_in, is_off(after));
        let tail = frames(before.v_tail_frames, after_out(before, media), is_off(before));
        // Both at one cut leave one cut between the two pictures: where the L ends.
        let cut = if tail > 0 { join + tail } else { join - lead };
        (ranges[index - 1].1, ranges[index].0) = (cut, cut);
    }
    segments
        .iter()
        .zip(ranges)
        .filter(|(segment, range)| !is_off(segment) && range.1 > range.0)
        .map(|(segment, range)| part(segment, range, 0))
        .collect()
}

/// V2: every cover once (one over two segments is given with each), as long as its clip lasts.
fn covers(input: &ProgramPlaylistBuildInput) -> Vec<(LayerClip, &ProgramCoverInput)> {
    let mut covers: Vec<&ProgramCoverInput> = Vec::new();
    for segment in &input.segments {
        for cover in segment.covers.iter().filter(|cover| cover_is_available(cover, segment.record_range)) {
            if !covers.iter().any(|known| known.cover_id == cover.cover_id) {
                covers.push(cover);
            }
        }
    }
    covers.sort_by_key(|cover| (cover.record_range.in_frame, cover.record_range.out_frame));
    let mut free = 0;
    let mut clips = Vec::new();
    for cover in covers {
        let start = cover.record_range.in_frame.max(free);
        let end = cover_available_record_end(cover).min(input.duration_frames);
        if end <= start {
            continue;
        }
        free = end;
        let source = cover.source_range.source_in.max(0) - cover.record_range.in_frame;
        let clip = LayerClip {
            id: cover.cover_id.clone(),
            clip_id: cover.clip_id.trim().to_string(),
            record: (start, end),
            source: (start + source, end + source),
            channel: cover.a2_source_channel,
        };
        clips.push((clip, cover));
    }
    clips
}

/// `clip` starting `lead` frames earlier and ending `tail` later; negative: later and earlier.
fn stretched(mut clip: LayerClip, lead: i64, tail: i64) -> Option<LayerClip> {
    (clip.record.0, clip.source.0) = (clip.record.0 - lead, clip.source.0 - lead);
    (clip.record.1, clip.source.1) = (clip.record.1 + tail, clip.source.1 + tail);
    (clip.record.1 > clip.record.0).then_some(clip)
}

/// A1: the sound of every segment that is heard, with the J and L (or the hole) of its cuts.
fn segment_sounds(segments: &[ProgramSegmentInput], media: &BTreeMap<String, ResolvedProgramMedia>) -> Vec<LayerClip> {
    let heard = |segment: &ProgramSegmentInput| !segment.a1_off && media.get(segment.clip_id.trim()).is_some_and(|media| media.has_audio);
    let mut sounds = Vec::new();
    for (index, segment) in segments.iter().enumerate().filter(|(_, segment)| heard(segment)) {
        let length = segment.record_range.frame_len();
        let previous = index.checked_sub(1).map(|index| &segments[index]);
        let next = segments.get(index + 1);
        // A sound goes over a cut only into another sound; a hole needs none.
        let lead = match previous {
            Some(_) if segment.a1_lead_frames < 0 => segment.a1_lead_frames.max(-length),
            Some(previous) if heard(previous) => segment.a1_lead_frames.min(previous.record_range.frame_len()).min(segment.source_range.source_in.max(0)),
            _ => 0,
        };
        let tail = match next {
            Some(_) if segment.a1_tail_frames < 0 => segment.a1_tail_frames.max(-length),
            Some(next) if heard(next) => segment.a1_tail_frames.min(next.record_range.frame_len()).min(after_out(segment, media)),
            _ => 0,
        };
        let own = part(segment, (segment.record_range.in_frame, segment.record_range.out_frame), segment.a1_source_channel);
        sounds.extend(stretched(own, lead, tail));
    }
    sounds
}

/// The A2 of the covers that are heard, with their own J and L (or hole).
fn cover_sounds(covers: &[(LayerClip, &ProgramCoverInput)], media: &BTreeMap<String, ResolvedProgramMedia>, program_end: i64) -> Vec<LayerClip> {
    let heard: Vec<_> = covers.iter().filter(|(clip, cover)| !cover.a2_off && media.get(&clip.clip_id).is_some_and(|media| media.has_audio)).collect();
    heard
        .iter()
        .enumerate()
        .filter_map(|(index, (clip, cover))| {
            let length = clip.record.1 - clip.record.0;
            let room_before = match index.checked_sub(1).map(|index| heard[index].0.record) {
                Some((start, end)) if end == clip.record.0 => end - start,
                Some((_, end)) => clip.record.0 - end,
                None => clip.record.0,
            };
            let room_after = match heard.get(index + 1).map(|next| next.0.record) {
                Some((start, end)) if start == clip.record.1 => end - start,
                Some((start, _)) => start - clip.record.1,
                None => program_end - clip.record.1,
            };
            let frames_after = media.get(&clip.clip_id).map_or(0, |media| (media.duration_frames - clip.source.1).max(0));
            let lead = cover.a2_lead_frames.max(-length).min(room_before).min(clip.source.0);
            let tail = cover.a2_tail_frames.max(-length).min(room_after).min(frames_after);
            stretched(clip.clone(), lead, tail)
        })
        .collect()
}

/// The A2 of a Ton where it goes into the Off next to it, only where no cover is heard.
fn ton_sounds(segments: &[ProgramSegmentInput], media: &BTreeMap<String, ResolvedProgramMedia>, covers: &[LayerClip]) -> Vec<LayerClip> {
    let has_sound = |segment: &ProgramSegmentInput| !segment.a2_off && media.get(segment.clip_id.trim()).is_some_and(|media| media.has_audio);
    let mut sounds = Vec::new();
    for pair in segments.windows(2) {
        let (before, after) = (&pair[0], &pair[1]);
        let join = after.record_range.in_frame;
        let (segment, record) = if !is_off(before) && is_off(after) && has_sound(before) {
            (before, (join, join + before.a2_tail_frames.min(after.record_range.frame_len()).min(after_out(before, media))))
        } else if is_off(before) && !is_off(after) && has_sound(after) {
            (after, (join - after.a2_lead_frames.min(before.record_range.frame_len()).min(after.source_range.source_in.max(0)), join))
        } else {
            continue;
        };
        let mut from = record.0;
        for cover in covers.iter().map(|cover| cover.record).chain([(record.1, record.1)]) {
            let to = cover.0.min(record.1);
            if to > from {
                sounds.push(part(segment, (from, to), segment.a2_source_channel));
            }
            from = from.max(cover.1);
        }
    }
    sounds
}
