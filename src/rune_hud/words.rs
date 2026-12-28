//! General › Show live transcript inside the Dot scope capsule: the capsule
//! widens into one panel, the dots across its top up to the time, and the
//! last lines of what was said on its side away from the screen's edge.
//! Where the capsule can't take them (`clock::in_capsule`, or a capsule in the
//! menu bar) the plate beside the HUD shows them ([`crate::rune_ui::live_text`]).

use rune::text::TextSystem;
use rune::{El, OverlayHandle, Transition, el};

use super::dot_scope::{Placement, Pose, lab};
use super::spring::{REDUCED_FADE, Spec, Spring};
use super::{Hud, clock};
use crate::rune_ui::live_text::{CAPSULE_LINES, capsule_words, notice_up, words_style};
use crate::transcription::engine::Partial;

/// The panel's width, the dots and the time included.
pub(super) const PANEL_WIDTH: f32 = 380.0;
/// The words' room from the panel's sides.
const SIDE: f32 = 12.0;
/// One line of words.
const LINE: f32 = 20.0;
/// The words' room from the dots' row, and from the panel's far edge.
const NEAR: f32 = 2.0;
const FAR: f32 = 10.0;
/// How much text the panel lays out: far more than it shows. A longer
/// dictation leaves its start out, a whole step at a time, so the lines on
/// screen break anew only once in many words.
const TEXT_STEP: usize = 800;
/// The most the panel adds to the capsule's height.
#[cfg(test)]
pub(super) const MOST: f32 = NEAR + LINE * CAPSULE_LINES as f32 + FAR;

const OPEN_SPRING: Spec = Spec::new(0.32, 0.0);
const LINE_SPRING: Spec = Spec::new(0.24, 0.0);

/// Whether the capsule itself shows live words as things are set.
pub(crate) fn in_capsule() -> bool {
    clock::in_capsule() && lab().placement == Placement::Below
}

/// `said` without the start that has long scrolled away, and how many bytes
/// that was.
fn newest(said: Partial) -> (Partial, usize) {
    let past = said.stable.len().saturating_sub(TEXT_STEP) / TEXT_STEP * TEXT_STEP;
    if past == 0 {
        return (said, 0);
    }
    let from = said.stable.ceil_char_boundary(past);
    let from = said.stable[from..]
        .find(char::is_whitespace)
        .map_or(from, |space| from + space);
    let stable = said.stable[from..].trim_start().to_owned();
    (Partial { stable, ..said }, from)
}

/// Hands each change of the live words to the HUD while its capsule shows
/// them.
pub(super) fn watch(hud: OverlayHandle<Hud>) {
    crate::dictation::live_text::watch(move |partial| {
        if partial.is_some() && !in_capsule() {
            return;
        }
        let partial = partial.cloned();
        hud.update_if(move |hud, _| {
            let changes = partial.is_some() || hud.clock.words.live;
            if changes {
                hud.clock.words.set(partial);
            }
            changes
        });
    });
}

/// The live words in the capsule.
pub(super) struct Words {
    text: Partial,
    /// Whether a recording is still publishing; its last words stay drawn
    /// while the panel closes.
    live: bool,
    /// The words changed since they were last measured.
    fresh: bool,
    /// Whether the panel rises from the dots' row: the HUD is on the
    /// screen's lower edge.
    pub(super) up: bool,
    /// How far the panel is open, 0 to 1.
    open: Spring,
    /// The height of all its lines, pt; the newest [`CAPSULE_LINES`] show.
    lines: Spring,
    /// Bytes of the start that `text` leaves out.
    skipped: usize,
}

impl Default for Words {
    fn default() -> Self {
        Self {
            text: Partial::default(),
            live: false,
            fresh: false,
            up: false,
            open: Spring::at(0.0),
            lines: Spring::at(0.0),
            skipped: 0,
        }
    }
}

impl Words {
    /// The recording's words so far, or `None` once it ended.
    pub(super) fn set(&mut self, partial: Option<Partial>) {
        let words = partial
            .filter(|said| !said.stable.trim().is_empty() || !said.tentative.trim().is_empty());
        self.live = words.is_some();
        if let Some(words) = words {
            let (text, skipped) = newest(words);
            if skipped != self.skipped {
                self.skipped = skipped;
                self.lines.jump(0.0);
            }
            self.text = text;
            self.fresh = true;
        }
    }

    /// The HUD hid, or a new recording starts: closed, with no old words.
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }

    /// The words it lays out.
    pub(super) fn said(&self) -> String {
        format!("{}{}", self.text.stable, self.text.tentative)
    }

    /// Counts the lines of words that changed.
    pub(super) fn measure(&mut self, text: &mut TextSystem, scale: f32) {
        if !std::mem::take(&mut self.fresh) {
            return;
        }
        let said = self.said();
        let width = PANEL_WIDTH - 2.0 * SIDE;
        let lines = text
            .layout_rich(said.trim(), &[], words_style(), scale, Some(width * scale))
            .len()
            .max(1);
        self.lines.target = LINE * lines as f32;
        if self.open.x <= 0.0 || self.lines.x <= 0.0 {
            // It opens at its size, and only then grows line by line.
            self.lines.jump(self.lines.target);
        }
    }

    pub(super) fn step(&mut self, dt: f32, reduce: bool) {
        self.up = !super::live_text_place().below();
        // A notice on the plate takes the words' place, as it does there.
        let open = f32::from(u8::from(self.live && !notice_up()));
        let settle = |spring: &mut Spring, target: f32, spec: Spec| {
            let spec = if reduce { REDUCED_FADE } else { spec };
            spring.step_to(target, spec, dt);
            if (spring.x - target).abs() < 0.002 && spring.v.abs() < 0.02 {
                spring.jump(target);
            }
        };
        settle(&mut self.open, open, OPEN_SPRING);
        let lines = self.lines.target;
        settle(&mut self.lines, lines, LINE_SPRING);
    }

    /// Whether the panel shows or is about to.
    pub(super) fn active(&self) -> bool {
        self.live || self.open.x > 0.0
    }

    /// How far the panel is open, 0 to 1.
    pub(super) fn open(&self) -> f32 {
        self.open.x.clamp(0.0, 1.0)
    }

    /// The capsule's extra height: positive down, negative up.
    pub(super) fn height(&self) -> f32 {
        let height = (NEAR + self.room() + FAR) * self.open.x.clamp(0.0, 1.0);
        if self.up { -height } else { height }
    }

    /// The room its shown lines take, pt.
    fn room(&self) -> f32 {
        self.lines.x.clamp(0.0, LINE * CAPSULE_LINES as f32)
    }

    /// The words in the panel whose plate has its left end at `left` and its
    /// middle at `middle`, in window points.
    pub(super) fn el(&self, pose: &Pose, left: f32, middle: f32, scale: f32) -> Option<El> {
        // They come in once the panel has room for them, and leave first.
        let t = ((self.open.x - 0.5) / 0.45).clamp(0.0, 1.0);
        let opacity = pose.opacity * t * t * (3.0 - 2.0 * t);
        if opacity <= 0.005 {
            return None;
        }
        let words = capsule_words(&self.text)?;
        let height = self.height();
        let edge = pose.height * 0.5 * scale;
        let room = (height.abs() - NEAR - FAR).max(0.0);
        let box_ = el()
            .key("hud-words")
            .size(PANEL_WIDTH - 2.0 * SIDE, room)
            .clip_rounded(0.0)
            .opacity(opacity)
            .transition(Transition::none())
            // Read out, each change would interrupt the person speaking.
            .a11y_hidden()
            .child(
                el().key("hud-words-lines")
                    // Older lines scroll off the top.
                    .absolute(0.0, self.room() - self.lines.x)
                    .w(PANEL_WIDTH - 2.0 * SIDE)
                    .transition(Transition::none())
                    .child(words),
            );
        Some(if height >= 0.0 {
            box_.absolute(left + SIDE * scale, middle + edge + NEAR)
        } else {
            box_.absolute(left + SIDE * scale, middle - edge - NEAR - room)
        })
    }
}
