//! The keys of a source timeline, the same in every form that shows one (user 2026-10-16:
//! the source timeline behaves the same and has the same means everywhere; a new form
//! takes this piece as it is). Play, a frame step, IN/OUT at the playhead, IN or OUT
//! taken (Ctrl+I, Ctrl+O) and moved by the arrows, start/IN/OUT in order (Alt+arrows),
//! Home. It drives the universal source preview and the shown timeline; it knows no form,
//! no story, no database. A form routes a catalog action here only while its source
//! timeline has the keyboard (the panels are the form's own).

use qnc_source_mark_focus::MarkKey;
use qnc_source_preview::SourcePreview;
use qnc_timeline_model::TimelineProjection;

pub const MODULE_ID: &str = "qnc.module.source-panel";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The catalog actions this piece takes.
pub const ACTIONS: &[&str] = &[
    "play_pause",
    "step_back_frame",
    "step_forward_frame",
    "mark_in",
    "mark_out",
    "select_mark_in",
    "select_mark_out",
    "navigate_prev_object",
    "navigate_next_object",
    "playlist_input_start",
    "go_to_mark_in",
    "clear_focus",
    "undo_object",
    "monitor_auto",
    "monitor_on",
];

/// What the keyboard took on the source timeline: a mark taken with Ctrl+I/O or the
/// Alt+arrows (the timeline keeps which one).
#[derive(Debug, Clone, Default)]
pub struct SourcePanel {
    mark_taken: bool,
    /// A play from IN to OUT.
    play: RangePlay,
    /// The word of the transcript a click put the playhead on (its first frame and the frame
    /// past its last): while the playhead stays there, O puts OUT at the word's end (user
    /// 2026-11-08: "OUT is set before the chosen word, it should be at its end").
    word: Option<(u64, u64)>,
    /// Where IN and OUT were when they were taken (undo in the zoom).
    origin: [Option<Option<u64>>; 2],
}

impl SourcePanel {
    pub fn new() -> Self {
        Self::default()
    }

    /// Once a frame: a play of the clip started before the user's OUT stops on OUT (user
    /// 2026-11-01: a statement plays from IN to OUT and stops there). A play started on or
    /// after OUT plays on, unless a statement is shown (`statement`): then a play started
    /// outside its IN..OUT starts from IN (user 2026-11-23: "pley izjava i složenih izjava ide
    /// od IN do OUT izjava"). A program (story, SubSegment) is not the clip and is left alone.
    pub fn stop_on_out(&mut self, preview: &mut SourcePreview, timeline: &TimelineProjection, statement: bool) {
        let out = timeline.source_out_frame.map(|out| timeline.range_start_frame + out);
        let start = timeline.source_in_frame.map_or(timeline.range_start_frame, |at| timeline.range_start_frame + at);
        let from_in = statement.then_some(start);
        let frame = preview.clip_frame();
        self.play.follow(preview, frame, out, from_in);
    }

    /// A click on a word of the transcript put the playhead on it (`from..to`, clip frames).
    pub fn chose_word(&mut self, from: u64, to: u64) {
        self.word = (to > from).then_some((from, to));
    }

    /// The word chosen while the playhead is still on its first frame.
    fn word_at_playhead(&self, preview: &SourcePreview, timeline: &TimelineProjection) -> Option<(u64, u64)> {
        let at = preview.clip_frame().or(timeline.confirmed_frame())?;
        self.word.filter(|(from, _)| *from == at)
    }

    /// IN or OUT is taken: the arrows move it, Escape gives them back to the playhead.
    pub fn mark_taken(&mut self, timeline: &TimelineProjection) -> bool {
        self.mark_taken &= qnc_source_mark_focus::is_taken(timeline);
        self.mark_taken
    }

    /// Before IN (`in_mark`) or OUT is taken: where it is now, kept while marks stay taken.
    pub fn remember(&mut self, timeline: &TimelineProjection, in_mark: bool) {
        // Both, when the first mark is taken: Cancel and Close give back IN and OUT.
        if !self.mark_taken(timeline) {
            self.origin = [Some(timeline.source_in_frame), Some(timeline.source_out_frame)];
        }
        let now = if in_mark { timeline.source_in_frame } else { timeline.source_out_frame };
        self.origin[usize::from(!in_mark)].get_or_insert(now);
    }

    /// Where IN and OUT were when the marks were first taken (the zoom's middle holds that picture,
    /// docs/zoom-skeleton.md [B]); meaningful only while a mark is taken.
    pub fn origin(&self) -> (Option<u64>, Option<u64>) {
        (self.origin[0].flatten(), self.origin[1].flatten())
    }

    /// IN and OUT back where they were when a mark was first taken (Cancel, user 2026-11-20:
    /// "odustani vraća stare postavke"); the mark stays taken.
    fn back_to_origin(&mut self, preview: &mut SourcePreview, timeline: &mut TimelineProjection) -> bool {
        let in_mark = timeline.source_mark_focus == qnc_timeline_model::TimelineSourceMarkFocus::In;
        let from = self.origin[0].unwrap_or(timeline.source_in_frame);
        let to = self.origin[1].unwrap_or(timeline.source_out_frame);
        self.put_marks(preview, timeline, in_mark, from, to)
    }

    /// IN and OUT to `from` and `to`, the mark taken stays taken; false when nothing changes or IN
    /// would not be before OUT.
    fn put_marks(&mut self, preview: &mut SourcePreview, timeline: &mut TimelineProjection, in_mark: bool, from: Option<u64>, to: Option<u64>) -> bool {
        if from.zip(to).is_some_and(|(from, to)| from >= to) || (from, to) == (timeline.source_in_frame, timeline.source_out_frame) {
            return false;
        }
        (timeline.source_in_frame, timeline.source_out_frame) = (from, to);
        mark_cue(preview, qnc_source_mark_focus::take(timeline, in_mark))
    }

    /// Undo: only the mark taken now goes back where it was when it was first taken, the other one
    /// stays where it is (AGENTS 3a, user 2026-11-29); it stays taken.
    fn taken_to_origin(&mut self, preview: &mut SourcePreview, timeline: &mut TimelineProjection) -> bool {
        let in_mark = timeline.source_mark_focus == qnc_timeline_model::TimelineSourceMarkFocus::In;
        let (mut from, mut to) = (timeline.source_in_frame, timeline.source_out_frame);
        let (mark, origin) = if in_mark { (&mut from, self.origin[0]) } else { (&mut to, self.origin[1]) };
        *mark = origin.unwrap_or(*mark);
        self.put_marks(preview, timeline, in_mark, from, to)
    }

    /// Save (Enter, the zoom's Save): the marks stay where they are now and are let go; the
    /// owner writes them (a statement's new IN/OUT).
    pub fn keep_marks(&mut self, timeline: &mut TimelineProjection) -> bool {
        if !self.mark_taken(timeline) {
            return false;
        }
        self.mark_taken = false;
        qnc_source_mark_focus::release(timeline);
        true
    }

    /// A mark was taken by someone else (a segment edge opened with its mark taken).
    pub fn set_mark_taken(&mut self, taken: bool) {
        self.mark_taken = taken;
    }

    /// One catalog action of the source timeline. `None`: not one of its actions (or
    /// Escape with nothing taken), the form handles it; `Some(changed)`: taken here.
    pub fn route(&mut self, action_id: &str, preview: &mut SourcePreview, timeline: &mut TimelineProjection) -> Option<bool> {
        Some(match action_id {
            "play_pause" => preview.toggle_play(),
            // The arrows (and the wheel, which is the arrows) move a taken IN or OUT, in the timeline
            // and in its zoom alike (AGENTS 0.12; user 2026-11-20: "strelice u timeline pomiču
            // IN/OUT, mora i u zumu"); with nothing taken the playhead. Save writes, Cancel gives
            // back, Close gives back what was not saved.
            "step_back_frame" | "step_forward_frame" => {
                let frames = qnc_edit_step::frames(action_id).unwrap_or(1);
                if self.mark_taken(timeline) {
                    mark_cue(preview, qnc_source_mark_focus::nudge(timeline, frames))
                } else {
                    preview.step(frames)
                }
            }
            // A taken mark: I or O puts that mark at the playhead and it stays taken, a draft
            // until Save.
            "mark_in" | "mark_out" if self.mark_taken(timeline) => {
                let in_mark = action_id == "mark_in";
                let moved = if in_mark { timeline.with_source_in_at_confirmed() } else { timeline.with_source_out_at_confirmed() };
                let changed = (moved.source_in_frame, moved.source_out_frame) != (timeline.source_in_frame, timeline.source_out_frame);
                *timeline = moved;
                qnc_source_mark_focus::take(timeline, in_mark);
                changed
            }
            "mark_in" => {
                self.mark_taken = false;
                *timeline = timeline.with_source_in_at_confirmed();
                true
            }
            // OUT stops the play there (user 2026-10-19).
            "mark_out" => {
                self.mark_taken = false;
                // The playhead on a word chosen in the text: OUT after the word, not before it.
                *timeline = match self.word_at_playhead(preview, timeline) {
                    Some((_, to)) => timeline.with_source_out_at(to),
                    None => timeline.with_source_out_at_confirmed(),
                };
                preview.pause();
                true
            }
            // Undo (user 2026-11-29): the taken mark alone goes back to where it was; Escape gives back both.
            "undo_object" if self.mark_taken(timeline) => self.taken_to_origin(preview, timeline),
            "select_mark_in" | "select_mark_out" => {
                self.remember(timeline, action_id == "select_mark_in");
                let key = qnc_source_mark_focus::take(timeline, action_id == "select_mark_in");
                self.mark_taken = key != MarkKey::Refused;
                mark_cue(preview, key)
            }
            "navigate_prev_object" | "navigate_next_object" => {
                mark_cue(preview, qnc_source_mark_focus::adjacent(timeline, action_id == "navigate_prev_object"))
            }
            "playlist_input_start" => preview.cue(timeline.range_start_frame),
            // Alt+I: the playhead back to IN, the start of the SubClip (without a mark the start
            // of the clip), so Space plays it again (user 2026-10-28).
            "go_to_mark_in" => match in_frame(timeline) {
                Some(frame) => preview.cue(frame),
                None => false,
            },
            // The monitor's Auto | On switch (`qnc-monitor`), the same in every form.
            "monitor_auto" | "monitor_on" => preview.set_monitor_mode(action_id),
            // Close (Escape, the zoom's Close): what was not saved goes back, the mark is let go.
            "clear_focus" if self.mark_taken(timeline) => {
                self.back_to_origin(preview, timeline);
                self.mark_taken = false;
                mark_cue(preview, qnc_source_mark_focus::release(timeline))
            }
            _ => return None,
        })
    }
}

/// The source frame of IN the timeline shows (the user's, else the start of the clip).
pub fn in_frame(timeline: &TimelineProjection) -> Option<u64> {
    timeline.visible_source_marks().map(|(in_frame, _)| timeline.range_start_frame + in_frame)
}

/// A taken or moved mark: the playhead goes to it.
pub fn mark_cue(preview: &mut SourcePreview, key: MarkKey) -> bool {
    match key {
        MarkKey::Cue(frame) => preview.cue(frame),
        MarkKey::Changed => true,
        MarkKey::Refused => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marked() -> TimelineProjection {
        TimelineProjection::new(0, 100).with_playhead(10).with_source_in_at_confirmed().with_playhead(40).with_source_out_at_confirmed()
    }

    #[test]
    fn undo_puts_only_the_taken_mark_back_where_it_was() {
        let (mut panel, mut preview, mut timeline) = (SourcePanel::new(), SourcePreview::default(), marked());
        panel.route("select_mark_in", &mut preview, &mut timeline);
        panel.route("step_forward_frame", &mut preview, &mut timeline);
        panel.route("select_mark_out", &mut preview, &mut timeline);
        panel.route("step_forward_frame", &mut preview, &mut timeline);
        assert_eq!((timeline.source_in_frame, timeline.source_out_frame), (Some(11), Some(41)));
        panel.route("undo_object", &mut preview, &mut timeline);
        assert_eq!((timeline.source_in_frame, timeline.source_out_frame), (Some(11), Some(40)), "OUT is the one taken");
        panel.route("select_mark_in", &mut preview, &mut timeline);
        panel.route("undo_object", &mut preview, &mut timeline);
        assert_eq!((timeline.source_in_frame, timeline.source_out_frame), (Some(10), Some(40)), "back where IN was first taken");
        assert!(panel.mark_taken(&timeline), "it stays taken");
    }

    #[test]
    fn a_taken_in_moves_with_the_arrows_and_escape_gives_them_back() {
        let (mut panel, mut preview, mut timeline) = (SourcePanel::new(), SourcePreview::default(), marked());
        panel.route("select_mark_in", &mut preview, &mut timeline);
        assert!(panel.mark_taken(&timeline));
        panel.route("step_forward_frame", &mut preview, &mut timeline);
        assert_eq!(timeline.source_in_frame, Some(11), "the arrow moved IN");
        assert_eq!(panel.route("clear_focus", &mut preview, &mut timeline), Some(true));
        assert!(!panel.mark_taken(&timeline));
        assert_eq!(panel.route("clear_focus", &mut preview, &mut timeline), None, "nothing taken: the form's Escape");
    }

    #[test]
    fn go_to_mark_in_is_the_users_in_or_the_start_of_the_clip() {
        assert_eq!(in_frame(&marked()), Some(10));
        assert_eq!(in_frame(&TimelineProjection::new(0, 100).with_playhead(25)), Some(0));
    }

    #[test]
    fn i_and_o_mark_at_the_playhead_and_other_actions_are_the_forms() {
        let (mut panel, mut preview) = (SourcePanel::new(), SourcePreview::default());
        let mut timeline = TimelineProjection::new(0, 100).with_playhead(25);
        assert_eq!(panel.route("mark_in", &mut preview, &mut timeline), Some(true));
        assert_eq!(timeline.source_in_frame, Some(25));
        assert_eq!(panel.route("ingest_import_selected", &mut preview, &mut timeline), None);
    }
}


/// A play from IN to OUT (user 2026-11-23: "pley izjava i složenih izjava ide od IN do OUT
/// izjava"): followed once a frame with the frame the player shows. A play started before OUT
/// stops on OUT, with the playhead there; with `from_in` (a statement shown), a play started
/// outside IN..OUT goes to IN first. Only crossing OUT stops it, so the frames the player still
/// shows before a cue to IN lands do not.
#[derive(Debug, Clone, Default)]
pub struct RangePlay {
    playing: bool,
    stop_at: Option<u64>,
    last: Option<u64>,
}

impl RangePlay {
    pub fn follow(&mut self, preview: &mut SourcePreview, frame: Option<u64>, out: Option<u64>, from_in: Option<u64>) {
        let playing = preview.player_view().playing();
        if playing && !self.playing {
            self.stop_at = None;
            self.last = frame;
            if let (Some(out), Some(frame)) = (out, frame) {
                match from_in {
                    Some(start) if start < out && (frame < start || frame >= out) => {
                        preview.cue(start);
                        self.stop_at = Some(out);
                    }
                    _ if frame < out => self.stop_at = Some(out),
                    _ => {}
                }
            }
        }
        self.playing = playing;
        if !playing {
            self.stop_at = None;
            return;
        }
        if let (Some(out), Some(frame)) = (self.stop_at, frame) {
            if frame >= out && self.last.is_some_and(|last| last < out) {
                self.stop_at = None;
                preview.pause();
                preview.cue(out);
            }
        }
        if frame.is_some() {
            self.last = frame;
        }
    }
}