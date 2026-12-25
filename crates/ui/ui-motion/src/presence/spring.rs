//! A surface's life when its host says whether it is shown, for the sheet and the edge panel.
//!
//! Its first showing on mount is an arrival no hand touched, so it plays its entrance keyframe
//! (`peek-in`, `panel-in`). Every change after that is driven motion (design/05 section 14): one
//! spring in Rust, `--present-p` from 0 (gone) to 1 (shown), carries the exit and any later
//! entrance, so a show while it leaves turns it back from where it is at the speed it has instead
//! of starting over, and `on_hidden` runs once the spring has come to rest at 0, so a host that
//! unmaps its surface never cuts the exit short.
//!
//! The stage lives in a `CopyValue`, not a signal: it changes in render, from the caller's
//! `shown`, and the entrance timer's phase and the spring's frames are what re-render the
//! surface.

use crate::anim::Anim;
use crate::detail::touch::Touch;
use crate::timer::{MotionTimer, TimerPhase, use_motion_timer};
use crate::{
    spring::SpringPhase,
    spring_spec::{SpringResponse, SpringSpec},
    timeline::spring::PxPerUnit,
    use_spring::{SpringMotion, use_spring_motion},
};
use dioxus::core::queue_effect;
use dioxus::prelude::*;

/// How many pixels the whole showing spans, for the spring's rest: a hundredth of it is well
/// under a visible step of a slide or a fade.
const SHOWING_PX: f32 = 40.0;

/// Where a surface is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stage {
    /// Shown on mount: its entrance keyframe plays, then it is at rest.
    Arrival,
    /// Shown, driven by the spring: entering until the spring settles, then at rest.
    Up,
    /// Hidden, on its way out.
    Leaving,
    /// Hidden, and its exit has come to rest: nothing drawn.
    Gone,
    /// Mounted hidden, no hand has touched it yet: nothing drawn, no spring drive.
    Unmounted,
}

/// What one render's `shown` does to a surface at `stage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Nothing changes.
    Stay,
    /// Shown after leaving or gone: spring in again (and rejoin the layer stack).
    Enter,
    /// Hidden while up: spring out (and leave the layer stack).
    Leave,
}

/// The step from `stage` given the caller's `shown`.
pub(crate) fn step(stage: Stage, shown: bool) -> Step {
    match (stage, shown) {
        (Stage::Leaving | Stage::Gone | Stage::Unmounted, true) => Step::Enter,
        (Stage::Arrival | Stage::Up, false) => Step::Leave,
        (Stage::Arrival | Stage::Up, true)
        | (Stage::Leaving | Stage::Gone | Stage::Unmounted, false) => Step::Stay,
    }
}

/// Where the spring stands for `shown`.
fn place(shown: bool) -> f32 {
    if shown { 1.0 } else { 0.0 }
}

/// The surface's showing for one render.
#[derive(Clone, Copy, Debug)]
pub struct SpringPresence {
    stage: CopyValue<Stage>,
    entrance: MotionTimer,
    spring: SpringMotion,
    /// What this render's `shown` changed, for the caller to act on the layer stack.
    pub step: Step,
}

impl SpringPresence {
    /// Whether the surface is drawn at all: not once gone.
    #[must_use]
    pub fn drawn(&self) -> bool {
        !matches!(*self.stage.peek(), Stage::Gone | Stage::Unmounted)
    }

    /// `data-presence`: entering, present, or leaving.
    #[must_use]
    #[expect(
        clippy::float_cmp,
        reason = "a spring that has come to rest reports exactly its target position, 1.0"
    )]
    pub fn slug(&self) -> &'static str {
        match *self.stage.peek() {
            Stage::Arrival => match self.entrance.phase() {
                TimerPhase::Settled => "present",
                TimerPhase::Idle | TimerPhase::Running => "entering",
            },
            Stage::Up => {
                let frame = self.spring.peek();
                match (frame.phase(), frame.position() == 1.0) {
                    (SpringPhase::Rest, true) => "present",
                    (SpringPhase::Rest, false) | (SpringPhase::Moving, _) => "entering",
                }
            }
            Stage::Leaving | Stage::Gone | Stage::Unmounted => "leaving",
        }
    }

    /// Whether the surface is on its way out: its scrim fades with it.
    #[must_use]
    pub fn leaving(&self) -> bool {
        *self.stage.peek() == Stage::Leaving
    }

    /// `data-drive`: `spring` once the spring draws it, nothing while its first entrance plays.
    #[must_use]
    pub fn drive(&self) -> Option<&'static str> {
        match *self.stage.peek() {
            Stage::Arrival | Stage::Unmounted => None,
            Stage::Up | Stage::Leaving | Stage::Gone => Some("spring"),
        }
    }

    /// The spring's place for the stylesheet, `--present-p:0.500`.
    #[must_use]
    pub fn style(&self) -> String {
        format!("--present-p:{}", self.spring.peek().css())
    }
}

/// The showing hook. `shown` is the caller's (`None`: always shown); `entrance` is the keyframe
/// its first showing plays; `on_hidden` runs when a hidden surface's spring comes to rest.
#[must_use]
pub fn use_spring_presence(
    shown: Option<bool>,
    on_hidden: Option<EventHandler<()>>,
    entrance: Anim,
) -> SpringPresence {
    let now = shown.unwrap_or(true);
    let timer = use_motion_timer(entrance);
    let spring = use_spring_motion(place(now), PxPerUnit(SHOWING_PX));
    // Subscribe: each frame, and the rest, renders the surface again.
    let frame = spring.frame();
    let mut stage = use_hook(|| {
        CopyValue::new(if now {
            Stage::Arrival
        } else {
            Stage::Unmounted
        })
    });
    use_hook(|| {
        if now {
            timer.start(EventHandler::new(|()| {}));
        }
    });
    let step = step(*stage.peek(), now);
    match step {
        Step::Stay => {}
        Step::Enter => {
            stage.set(Stage::Up);
            let spec = SpringSpec::for_touch(Touch::Remote);
            queue_effect(move || spring.progress(1.0, spec));
        }
        Step::Leave => {
            stage.set(Stage::Leaving);
            let spec = SpringSpec::for_touch(Touch::Remote).response(SpringResponse::Quick);
            queue_effect(move || spring.progress(0.0, spec));
        }
    }
    let out = *stage.peek() == Stage::Leaving && step == Step::Stay;
    if out && frame.phase() == SpringPhase::Rest && frame.position() == 0.0 {
        stage.set(Stage::Gone);
        if let Some(on_hidden) = on_hidden {
            queue_effect(move || on_hidden.call(()));
        }
    }
    SpringPresence {
        stage,
        entrance: timer,
        spring,
        step,
    }
}

#[cfg(test)]
mod tests {
    use super::{Stage, Step, step};

    #[test]
    fn each_stage_steps_by_what_the_host_asks() {
        const CASES: &[(Stage, bool, Step)] = &[
            (Stage::Up, true, Step::Stay),
            (Stage::Up, false, Step::Leave),
            (Stage::Leaving, false, Step::Stay),
            (Stage::Leaving, true, Step::Enter),
            (Stage::Gone, false, Step::Stay),
            (Stage::Gone, true, Step::Enter),
        ];
        for &(stage, shown, want) in CASES {
            assert_eq!(step(stage, shown), want, "{stage:?} {shown:?}");
        }
    }
}
