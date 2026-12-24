//! Headless pictures: the size a viewport asks for, and time moving between two moments. The
//! PNGs land in the test's scratch directory for review; nothing compares them to a stored picture (the
//! rasteriser changes with Blitz revisions).

use dioxus::prelude::*;
use image::RgbaImage;
use std::time::Duration;
use ui_blitz::FileRoots;
use ui_components::components::controls::button_model::Answers;
use ui_components::motion::pulse_key::PulseKey;
use ui_components::prelude::*;
use ui_components::style::tokens::control_size::ControlSize;
use ui_harness::harness::settle_until;
use ui_harness::{Harness, HarnessConfig, Viewport, snapshot, snapshot_at, snapshot_with};

const VIEW: Viewport = Viewport {
    width: 240,
    height: 120,
    scale_percent: 200,
};

#[allow(non_snake_case, reason = "components are named in PascalCase")]
fn ButtonApp() -> Element {
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            Button { answers: Answers::Return, label: "Send", onclick: |_| {} }
            ProgressIndicator { style: ProgressStyle::Spinner, progress: Progress::Unknown(Operation::Idle), size: ControlSize::Small }
        }
    }
}

/// How many distinct colours a frame holds: one means nothing was painted.
fn colours(frame: &RgbaImage) -> usize {
    let mut seen = frame.pixels().map(|pixel| pixel.0).collect::<Vec<_>>();
    seen.sort_unstable();
    seen.dedup();
    seen.len()
}

fn keep(frame: &RgbaImage, name: &str) {
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.png"));
    // A picture that cannot be kept is no failure of the test that took it.
    let _ = frame.save(&path);
}

#[test]
fn a_snapshot_has_the_viewport_size_in_device_pixels() {
    let frame = snapshot(ButtonApp, VIEW).expect("renders");
    keep(&frame, "button-at-rest");
    assert_eq!(frame.dimensions(), (480, 240));
    assert!(colours(&frame) > 16, "the frame is blank");
}

/// An ink square playing `fade`: a CSS motion that `snapshot_at` measures exactly.
#[allow(non_snake_case, reason = "components are named in PascalCase")]
fn FadeApp() -> Element {
    let (class, alias) = PulseKey::rest(Anim::Fade)
        .fired()
        .attrs()
        .expect("a fired pulse plays");
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div {
                class: "{class}",
                "data-pulse": alias,
                style: "width:60px; height:60px; margin:20px; background:var(--ink)",
            }
        }
    }
}

#[test]
fn a_fade_at_two_motion_moments() {
    let moments = [Duration::ZERO, Duration::from_millis(125)];
    let frames = snapshot_at(FadeApp, VIEW, &moments).expect("renders");
    assert_eq!(frames.len(), 2);
    for (frame, moment) in frames.iter().zip(moments) {
        keep(frame, &format!("fade-t{:03}", moment.as_millis()));
        assert_eq!(frame.dimensions(), (480, 240));
    }
    // The square fades in between the two moments, so time reached the document.
    assert_ne!(frames[0], frames[1], "nothing moved between 0 and 125 ms");
}

#[test]
fn a_moment_is_measured_from_the_first_frame_however_long_the_waits_took() {
    let first = Harness::new(FadeApp, VIEW).render().expect("renders");
    let frames = snapshot_at(FadeApp, VIEW, &[Duration::ZERO]).expect("renders");
    assert_eq!(frames, vec![first]);
}

#[allow(non_snake_case, reason = "components are named in PascalCase")]
fn SpinApp() -> Element {
    let operation = use_hook(|| Operation::Running(PendingToken::start()));
    rsx! {
        Ds { appearance: Appearance::default(), material: Material::Window,
            div { style: "position:relative; width:40px; height:40px; margin:20px",
                ProgressIndicator { style: ProgressStyle::Spinner, progress: Progress::Unknown(operation), size: ControlSize::Regular }
            }
        }
    }
}

#[test]
fn the_spinner_turns() {
    // Three steps apart the lit spoke has gone a further quarter round (a twelfth per
    // `--t-spin-step`), so the spokes' shades sit elsewhere. The step is written as it is, a step
    // at a time, so the loop has nothing to interpolate.
    let mut harness = Harness::new(SpinApp, VIEW);
    let step = |h: &Harness| {
        h.attr(".ds-progress", "style")
            .and_then(|style| style.strip_prefix("--step:")?.parse::<u32>().ok())
    };
    settle_until(&mut harness, |h| step(h).is_some());
    let first = harness.render().expect("renders");
    let at = step(&harness).unwrap_or(0);
    settle_until(&mut harness, |h| {
        step(h).is_some_and(|now| (now + 12 - at) % 12 >= 3)
    });
    let later = harness.render().expect("renders");
    for (frame, name) in [(&first, "spin-first"), (&later, "spin-later")] {
        keep(frame, name);
        assert!(colours(frame) > 2, "the {name} frame is blank");
    }
    assert!(first != later, "the spinner did not turn between two steps");
}

/// A green square as an SVG, the shape the UI kit's icon masks and grain arrive in.
const GREEN_SVG: &str = "<svg xmlns='http://www.w3.org/2000/svg' width='10' height='10'><rect width='10' height='10' fill='rgb(0,160,0)'/></svg>";

/// Where the `file:` copy of [`GREEN_SVG`] lives: a folder of this process's own, written once,
/// so no other test process truncates it while it is read.
fn green_file() -> std::path::PathBuf {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    let dir = DIR.get_or_init(|| {
        let dir = tempfile::tempdir().expect("a scratch folder");
        std::fs::write(dir.path().join("green.svg"), GREEN_SVG).expect("write the svg");
        dir
    });
    dir.path().join("green.svg")
}

#[allow(non_snake_case, reason = "components are named in PascalCase")]
fn ImageApp() -> Element {
    let encoded = GREEN_SVG
        .replace('<', "%3C")
        .replace('>', "%3E")
        .replace(' ', "%20");
    let sheet = format!(
        ".from-data {{ width: 40px; height: 40px; background-image: url(\"data:image/svg+xml,{encoded}\") }}
         .from-file {{ width: 40px; height: 40px; background-image: url(\"file://{}\") }}",
        green_file().display()
    );
    rsx! {
        style { {sheet} }
        div { class: "from-data" }
        div { class: "from-file" }
    }
}

#[test]
fn data_and_file_images_land_before_the_snapshot() {
    let view = Viewport {
        width: 60,
        height: 100,
        scale_percent: 100,
    };
    // The app names the directory its file lives in, or the document would read no file.
    let roots = FileRoots::new([green_file()
        .parent()
        .map_or_default(std::path::PathBuf::from)]);
    let config = HarnessConfig::new(view).with_file_roots(roots);
    let frame = snapshot_with(ImageApp, config, &[Duration::from_secs(10)])
        .expect("renders")
        .pop()
        .expect("one frame per moment");
    keep(&frame, "images");
    // Inside the first tile of each 40 px box, stacked below the body's 8 px margin. (Blitz
    // paints an SVG background once at its intrinsic 10 px rather than tiling it; PNGs tile,
    // spike S8.)
    for (name, (x, y)) in [("data:", (12, 12)), ("file:", (12, 52))] {
        let [r, g, b, _] = frame.get_pixel(x, y).0;
        assert!(
            g > 120 && r < 60 && b < 60,
            "the {name} image did not land: rgb({r},{g},{b})"
        );
    }
}
