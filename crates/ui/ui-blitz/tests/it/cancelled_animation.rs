//! Blitz at the pinned rev keeps a CSS animation's last value on an element whose
//! `animation-name` goes away before the animation ends. The defence that holds on the unpatched
//! pin: a `SidePanel` whose entrance timer (wall clock) settles while the frame clock has barely
//! started the slide, and a hide taken back halfway through `panel-out`; neither may leave the
//! panel off its resting box.

use dioxus::prelude::*;
use std::time::Duration;
use ui_components::prelude::*;
use ui_harness::harness::settle_until;
use ui_harness::{Clock, Harness, HarnessConfig, Viewport};

fn at(x: f32, y: f32) -> Point {
    Point { x: Px(x), y: Px(y) }
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

static SHOWN: GlobalSignal<bool> = Signal::global(|| true);

#[expect(
    non_snake_case,
    reason = "a Dioxus component function is named in CamelCase"
)]
fn Center() -> Element {
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Popover, extent: RootExtent::Viewport,
            SidePanel { label: "Notification Center", shown: SHOWN(), width: Px(384.0),
                p { "Nothing new." }
            }
        }
    }
}

const PANEL_VIEW: Viewport = Viewport {
    width: 800,
    height: 500,
    scale_percent: 100,
};

fn presence(h: &Harness) -> Option<String> {
    h.attr(".ds-side-panel", "data-presence")
}

/// A point 20 px inside the panel's resting box (layout ignores transforms), at mid-height.
fn inside_resting_panel(h: &Harness) -> Point {
    let rest = h.rect(".ds-side-panel").expect("the panel is laid out");
    at(
        rest.origin.x.0 + 20.0,
        rest.origin.y.0 + rest.size.height.0 / 2.0,
    )
}

fn standard(anim: Anim) -> Duration {
    settle(anim, MotionLevel::Standard)
}

/// The entrance's timer settles on the wall clock while the frame clock has not moved (a first
/// frame that stalls): the panel turns present about a millisecond into its slide.
#[test]
fn a_panel_present_before_its_slide_has_played_still_comes_to_rest() {
    // Kept on Wall: this reproduces the split clock on purpose (a real futures-timer
    // settling while the harness's frame clock has barely advanced past the first frame),
    // which Virtual's unified clock cannot produce (its `advance` only fires a timer once the
    // frame clock reaches it, so this same scenario is proven inert there in
    // virtual_clock.rs::a_stalled_first_frame_cannot_end_the_entrance_early).
    let mut h = Harness::new(
        Center,
        HarnessConfig::new(PANEL_VIEW).with_clock(Clock::Wall),
    );
    assert_eq!(presence(&h).as_deref(), Some("entering"));
    // Real time must pass for the wall-clock timer to come due while the frame clock stands
    // still: that is the case under test, and no event announces a timer on the wall clock. A
    // sleep never ends early, so a slow machine only makes the timer later still.
    std::thread::sleep(standard(Anim::PanelIn) + ms(50));
    h.advance(ms(1));
    assert_eq!(
        presence(&h).as_deref(),
        Some("present"),
        "the timer settled"
    );
    h.advance(ms(600));
    assert!(!h.is_animating());
    let point = inside_resting_panel(&h);
    assert!(
        h.hits(point, ".ds-side-panel"),
        "the panel takes a press where it rests"
    );
}

/// Shown again halfway through its slide out: the hide is taken back at once (the panel is
/// present, playing `hold`, which moves nothing), comes to rest in place, and nothing is left of
/// the exit.
#[test]
fn a_hide_taken_back_midway_leaves_the_panel_at_rest() {
    let mut h = Harness::new(
        Center,
        HarnessConfig::new(PANEL_VIEW).with_clock(Clock::Virtual),
    );
    settle_until(&mut h, |h| presence(h).as_deref() == Some("present"));
    h.within(|| *SHOWN.write() = false);
    h.advance(standard(Anim::PanelOut) / 2);
    assert_eq!(presence(&h).as_deref(), Some("leaving"));
    h.within(|| *SHOWN.write() = true);
    h.advance(ms(1));
    assert_eq!(
        presence(&h).as_deref(),
        Some("present"),
        "taken back at once: it never left"
    );
    h.advance(ms(600));
    assert!(!h.is_animating());
    let point = inside_resting_panel(&h);
    assert!(
        h.hits(point, ".ds-side-panel"),
        "the panel takes a press where it rests"
    );
}
