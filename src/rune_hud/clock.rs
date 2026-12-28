//! General › Show recording time: how long the recording has run, inside the
//! Dot scope capsule at its right end. The capsule grows to hold it, staying
//! centred, and closes up again once the recording ends. Where the capsule
//! has no room (the Classic indicator, the notch, a hidden indicator) the
//! plate beside the HUD shows the time instead ([`crate::rune_ui::live_text`]).

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use rune::compose::Frame;
use rune::{Cx, El, Transition, el};

use super::dot_scope::{self, Placement, Pose, Tuning};
use super::hover_lock::{self, SINGLE_WING};
use super::hud_placement::Layout;
use super::spring::{REDUCED_FADE, Spec, Spring};
use super::words::{PANEL_WIDTH, Words};
use super::{Hud, HudEvent, PLATE_ROOM, WINDOW};
use crate::app_settings::IndicatorPosition;
use crate::rune_ui::live_text::{clock_text, elapsed};

/// Opens and closes with the capsule's own morph.
const WING_SPRING: Spec = Spec::new(0.3, 0.1);
/// The capsule's extra width for `00:00`, and for `1:00:00` from an hour on.
const WING: f32 = 45.0;
const HOUR_WING: f32 = 58.0;
/// How far the time sits left of its wing's middle: the dots fade out before
/// their end, while the capsule's right end is round.
const NUDGE: f32 = 3.0;
/// Room the capsule leaves for its shadow either side of it in the window.
const SHADOW: f32 = 12.0;

/// Whether the capsule can show the time as things are set, rather than the
/// plate beside it.
pub(crate) fn in_capsule() -> bool {
    fits(
        crate::labs::classic_indicator(),
        crate::labs::notch_indicator(),
        crate::app_settings::indicator_position(),
        &dot_scope::lab(),
    )
}

fn fits(classic: bool, notch: bool, position: IndicatorPosition, tuning: &Tuning) -> bool {
    !classic
        && !notch
        && position != IndicatorPosition::Hidden
        && tuning.placement != Placement::Notch
        && tuning.width + HOUR_WING + SINGLE_WING + 2.0 * SHADOW <= PLATE_ROOM.0
}

/// What the capsule grows for: the recording's time, and its live words.
pub(super) struct Clock {
    /// When the recording started, while it runs.
    started: Option<Instant>,
    /// The time shown; it stays as the wing closes.
    label: String,
    /// The capsule's extra width.
    wing: Spring,
    /// Where the last step put the time and how visible it was, so the view
    /// is built again only when that moves.
    shown: [f32; 4],
    /// Whether the last view held the time.
    built: AtomicBool,
    pub(super) words: Words,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            started: None,
            label: String::new(),
            wing: Spring::at(0.0),
            shown: [0.0; 4],
            built: AtomicBool::new(false),
            words: Words::default(),
        }
    }
}

impl Clock {
    pub(super) fn handle(&mut self, event: &HudEvent, now: Instant) {
        match event {
            HudEvent::Started => {
                self.words.reset();
                self.started =
                    (crate::app_settings::indicator_timer() && in_capsule()).then_some(now);
                if self.started.is_some() {
                    self.label = elapsed(std::time::Duration::ZERO);
                }
            }
            HudEvent::Submitted { .. }
            | HudEvent::Discarded
            | HudEvent::Cancelled
            | HudEvent::Failed { .. }
            | HudEvent::Reset => self.started = None,
            _ => {}
        }
    }

    /// The HUD hid: the next show starts closed.
    pub(super) fn reset(&mut self) {
        self.started = None;
        self.wing.jump(0.0);
        self.words.reset();
    }

    /// Advances to `now`; whether the view must be built again.
    pub(super) fn step(&mut self, now: Instant, dt: f32, reduce: bool, pose: &Pose) -> bool {
        let mut changed = false;
        if let Some(started) = self.started {
            let label = elapsed(now.saturating_duration_since(started));
            changed = label != self.label;
            self.label = label;
        }
        let target = match self.started {
            None => 0.0,
            Some(_) if self.label.len() > "00:00".len() => HOUR_WING,
            Some(_) => WING,
        };
        let spec = if reduce { REDUCED_FADE } else { WING_SPRING };
        self.wing.step_to(target, spec, dt);
        if (self.wing.x - target).abs() < 0.02 && self.wing.v.abs() < 0.02 {
            self.wing.jump(target);
        }
        self.words.step(dt, reduce);
        let [wide, tall] = self.grow();
        let shown = [wide, tall, pose.width, pose.opacity * pose.scale];
        let moved = self
            .shown
            .iter()
            .zip(shown)
            .any(|(was, is)| (was - is).abs() > 0.005);
        self.shown = shown;
        (changed || moved) && (self.visible() || self.built())
    }

    /// The time's own width now, pt at the plate's own scale.
    fn width(&self) -> f32 {
        self.wing.x.max(0.0)
    }

    /// How much wider the capsule is now, and how far it reaches past the
    /// dots' row (y down), pt at the plate's own scale.
    pub(super) fn grow(&self) -> [f32; 2] {
        [self.width(), self.words.height()]
    }

    /// How far open the words' panel is, 0 to 1, and the room it gives the
    /// dots, pt: all of its width that the time doesn't take.
    pub(super) fn bar(&self) -> [f32; 2] {
        [self.words.open(), PANEL_WIDTH - self.width()]
    }

    fn visible(&self) -> bool {
        self.width() > 0.0 || self.words.active()
    }

    pub(super) fn built(&self) -> bool {
        self.built.load(Ordering::Acquire)
    }

    /// Whether frames need the wider capsule and its text: while it runs, closes,
    /// or is still in the last view. Only macOS has a plain frame path to skip to.
    #[cfg(any(test, target_os = "macos"))]
    pub(super) fn active(&self) -> bool {
        self.started.is_some() || self.visible() || self.built()
    }

    /// `layout` with the widened capsule centred where the plain one was. One
    /// that grows from its left edge stays there.
    pub(super) fn layout(&self, layout: Layout, pose: &Pose) -> Layout {
        let mut layout = layout;
        if !layout.anchor_left {
            layout.center[0] -= self.width() * 0.5 * pose.scale * layout.fit;
        }
        layout
    }

    /// The time over the capsule's right end, and the words past its dots.
    fn els(&self, layout: Layout, pose: &Pose) -> [Option<El>; 2] {
        let scale = pose.scale.max(0.001) * layout.fit.max(0.01);
        let layout = self.layout(layout, pose);
        let mut dots = WINDOW.0 * 0.5 + layout.center[0];
        if layout.anchor_left {
            dots += pose.width * layout.fit * 0.5;
        }
        let middle = WINDOW.1 * 0.5 + layout.center[1];
        let left = dots - pose.width * 0.5 * scale;
        [
            self.time(pose, left, middle, scale),
            self.words.el(pose, left, middle, scale),
        ]
    }

    fn time(&self, pose: &Pose, left: f32, middle: f32, scale: f32) -> Option<El> {
        let full = if self.label.len() > "00:00".len() {
            HOUR_WING
        } else {
            WING
        };
        // It comes in once the wing has room for it, and leaves first.
        let t = ((self.width() / full - 0.5) / 0.45).clamp(0.0, 1.0);
        let opacity = pose.opacity * t * t * (3.0 - 2.0 * t);
        if opacity <= 0.005 {
            return None;
        }
        let middle = [left + (pose.width + full * 0.5 - NUDGE) * scale, middle];
        Some(
            el().key("hud-clock")
                .absolute(middle[0] - full * 0.5, middle[1] - pose.height * 0.5)
                .size(full, pose.height)
                .center()
                .opacity(opacity)
                .scale(scale)
                .transition(Transition::none())
                // The HUD's own status says it records; a number that
                // changes each second would be read out each time.
                .a11y_hidden()
                .child(clock_text(&self.label)),
        )
    }
}

/// The HUD's view: Lock and Submit ([`hover_lock`]), and the time.
pub(super) fn view(hud: &Hud, cx: &mut Cx<Hud>) -> El {
    let root = hover_lock::view(hud, cx);
    let [time, words] = hud
        .drawn
        .as_ref()
        .map_or([None, None], |drawn| hud.clock.els(hud.layout, &drawn.pose));
    let built = time.is_some() || words.is_some();
    hud.clock.built.store(built, Ordering::Release);
    root.children(time).children(words)
}

/// Draws the view's elements over the capsule.
pub(super) fn draw_view(f: &mut Frame<'_, Hud>) {
    f.ui.set_fade_stops(f.rt.fade_stops());
    f.ui.prepare(
        f.device,
        f.queue,
        &mut f.rt.text.atlas,
        &f.rt.instances,
        f.size,
    );
    f.ui.encode_layers(f.encoder);
    let count = f.rt.instances.len() as u32;
    f.ui.draw_target_range_with(
        f.encoder,
        f.target,
        f.format,
        wgpu::LoadOp::Load,
        0..count,
        &mut |_, _| {},
    );
}

#[cfg(test)]
mod tests;
