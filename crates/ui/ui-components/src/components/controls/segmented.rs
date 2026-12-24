//! `SegmentedControl`: `NSSegmentedControl` (design/30 section 2.3): a few choices side by side
//! in one well, text or image segments.
//!
//! `SelectOne` selects one segment: the selection is one thumb that slides between equal
//! segments (design/27 section 5.15), driven motion (design/05 section 14): a spring in Rust
//! writes its place, so a second pick mid-slide redirects the thumb from where it is. The thumb
//! stands in the selected segment's own grid cell (`--seg-col`) and is shifted from there by
//! `--seg-dx` segments while it moves, so at rest it covers that segment exactly, whatever the
//! layout rounded the cells to. A label is drawn in the thumb's ink while the thumb is over it
//! (`data-thumb`), not on a timer of its own. `SelectAny` fills each selected segment and
//! `Momentary` fills the one held down; neither has a thumb to slide.
//!
//! Markup: `div.ds-segmented[data-size][data-tracking]` of `button.ds-segmented-segment`
//! (`icon`, `label`), then `span.ds-segmented-indicator`, the thumb, last so the segments keep
//! their child positions.

use crate::components::content::icon_view::IconView;
use crate::components::content::text_runs::text;
use crate::components::content::tip_text::TipText;
use crate::components::content::title_tip::use_tip;
use crate::components::controls::choice::Choice;
use crate::components::controls::glyph::glyph_size;
use crate::components::controls::press::{ActivationKeys, activates, disabled, use_pressing};
use crate::components::controls::segmented_thumb::{SEGMENT_PX, group_style, index_of, thumb_over};
use crate::focus::press_focus::on_mouse_down;
use crate::host::narrow;
use crate::root::common::Common;
use crate::stack::roving::{Rove, Roving};
use base_words::Word;
use dioxus::prelude::*;
use ui_core::vocab::{Availability, Check, Shortcut, selected_word};
use ui_motion::detail::touch::Touch;
use ui_motion::{
    spring_spec::{SpringResponse, SpringSpec},
    timeline::spring::PxPerUnit,
    use_spring::use_spring,
};
use ui_style::tokens::control_size::ControlSize;

/// How the segments select (`NSSegmentedControl.SwitchTracking`), with what is selected.
#[derive(Debug, Clone, PartialEq)]
pub enum Tracking<T> {
    /// One segment is selected; picking another moves the selection to it.
    SelectOne(T),
    /// Any number are selected; a pick reports the segment for the caller to add or remove.
    SelectAny(Vec<T>),
    /// None stays selected: a segment is down while it is pressed, and a pick reports it.
    Momentary,
}

/// `data-tracking`: the tracking's word, apart from its payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Word)]
enum TrackingWord {
    SelectOne,
    SelectAny,
    Momentary,
}

impl<T> Tracking<T> {
    fn word(&self) -> TrackingWord {
        match self {
            Tracking::SelectOne(_) => TrackingWord::SelectOne,
            Tracking::SelectAny(_) => TrackingWord::SelectAny,
            Tracking::Momentary => TrackingWord::Momentary,
        }
    }
}

impl<T: PartialEq> Tracking<T> {
    /// Whether `value` is selected.
    fn selects(&self, value: &T) -> bool {
        match self {
            Tracking::SelectOne(one) => one == value,
            Tracking::SelectAny(any) => any.contains(value),
            Tracking::Momentary => false,
        }
    }
}

/// The segment the arrows and Home and End move to from `at`: the next enabled one, stopping at
/// the ends.
fn rove_to(availability: &[Availability], at: usize, rove: Rove) -> Option<usize> {
    let items = availability.iter().copied().enumerate().collect();
    Roving::new(items, false)
        .focus(&at)
        .rove(rove)
        .focused()
        .copied()
        .filter(|to| *to != at)
}

/// One choice out of a few, or several, or none held.
///
/// `title` is the hover hint of the group as a whole: a Mac tooltip through the hover hub, as a
/// `Button`'s is (`title_tip`), written `Name  ⌘K` with `title_shortcut`; the group's accessible
/// name stays `label` in full. A segment with its own tip (an image-only one) keeps it, and the
/// group's shows over the others; inside a `Tooltip` it draws nothing, and outside a `Ds` it is
/// the plain `title` attribute.
#[component]
pub fn SegmentedControl<T: Clone + PartialEq + 'static>(
    label: String,
    choices: Vec<Choice<T>>,
    tracking: Tracking<T>,
    #[props(default)] size: ControlSize,
    #[props(default)] availability: Availability,
    #[props(default)] title: Option<String>,
    #[props(default)] title_shortcut: Option<Shortcut>,
    onchange: EventHandler<T>,
    #[props(default)] common: Common,
) -> Element {
    let name = common.aria_label.clone().unwrap_or(label);
    let tip = use_tip(title.map(|title| TipText::new(title).with_shortcut_opt(title_shortcut)));
    let values: Vec<T> = choices.iter().map(|choice| choice.value.clone()).collect();
    let lives: Vec<Availability> = choices.iter().map(|choice| choice.availability).collect();
    let at = match &tracking {
        Tracking::SelectOne(one) => index_of(&values, one),
        Tracking::SelectAny(_) | Tracking::Momentary => 0,
    };
    let count = choices.len().max(1);
    let mut asked = use_signal(|| None::<(usize, Touch)>);
    let touch = match *asked.peek() {
        Some((wanted, touch)) if wanted == at => touch,
        Some(_) | None => Touch::Remote,
    };
    let spec = SpringSpec::for_touch(touch).response(SpringResponse::Quick);
    let thumb = use_spring(narrow::count_f32(at), spec, PxPerUnit(SEGMENT_PX));
    let one = matches!(tracking, Tracking::SelectOne(_));
    let live = availability == Availability::Enabled;
    let class = common.class("ds-segmented");
    let data = common.data_attributes();
    let word = tracking.word();
    rsx! {
        div {
            id: common.id.clone(),
            class,
            role: if one { "radiogroup" } else { "group" },
            "aria-label": "{name}",
            title: tip.native(),
            "aria-description": tip.description(&name),
            "data-tip": tip.marker(&name),
            "data-size": size.slug(),
            "data-tracking": word.slug(),
            "data-availability": availability.slug(),
            "aria-disabled": availability.aria_disabled(),
            "aria-busy": availability.aria_busy(),
            style: group_style(count, at, thumb.position()),
            onkeydown: {
                let values = values.clone();
                move |event| {
                    let Some(rove) = Rove::of(&event.key()) else { return };
                    if !one || !live {
                        return;
                    }
                    if let Some(to) = rove_to(&lives, at, rove) {
                        event.prevent_default();
                        asked.set(Some((to, Touch::from_event(&event))));
                        onchange.call(values[to].clone());
                    }
                }
            },
            onpointerdown: {
                let tip = tip.clone();
                move |_| tip.press()
            },
            onmouseover: {
                let tip = tip.clone();
                move |event| tip.over(&event)
            },
            onmouseleave: {
                let tip = tip.clone();
                move |_| tip.out()
            },
            onmounted: {
                let tip = tip.clone();
                move |event| {
                    tip.mounted(&event);
                    common.mounted(event);
                }
            },
            ..data,
            for (index , choice) in choices.into_iter().enumerate() {
                Segment {
                    key: "{index}",
                    selected: tracking.selects(&choice.value),
                    thumb: one.then(|| thumb_over(thumb.position(), index)),
                    enabled: choice.availability,
                    group: availability,
                    size,
                    onpick: {
                        let picked = choice.value.clone();
                        move |touch: Touch| {
                            if one {
                                asked.set(Some((index, touch)));
                            }
                            onchange.call(picked.clone());
                        }
                    },
                    choice,
                }
            }
            if one {
                span { class: "ds-segmented-indicator", "aria-hidden": "true" }
            }
        }
        {tip.surface()}
    }
}

/// One segment: its image and its label. `thumb` says whether the sliding thumb is over it (a
/// `SelectOne` control only); `enabled` is the choice's own availability and `group` the
/// control's: a segment takes input only when both do.
#[component]
fn Segment<T: Clone + PartialEq + 'static>(
    choice: Choice<T>,
    selected: bool,
    thumb: Option<bool>,
    enabled: Availability,
    group: Availability,
    size: ControlSize,
    onpick: EventHandler<Touch>,
) -> Element {
    let pressing = use_pressing();
    let image_only = choice.label.plain_text().is_empty();
    let tip = use_tip(choice.name.clone().filter(|_| image_only).map(TipText::new));
    let live = enabled == Availability::Enabled && group == Availability::Enabled;
    let checked = if selected { Check::On } else { Check::Off };
    let under = if thumb.unwrap_or(selected) {
        "under"
    } else {
        "clear"
    };
    rsx! {
        button {
            r#type: "button",
            class: "ds-segmented-segment",
            role: if thumb.is_some() { "radio" } else { "button" },
            "aria-checked": thumb.is_some().then(|| checked.aria()),
            "aria-pressed": thumb.is_none().then(|| checked.aria()),
            // A `SelectOne` control is one stop in the tab order, its selected segment; the arrows
            // move within it.
            tabindex: match (thumb, selected) {
                (Some(_), false) => Some("-1"),
                (Some(_), true) | (None, _) => None,
            },
            // An image-only segment says nothing in words, so its name is read from here.
            "aria-label": choice.name.clone(),
            title: tip.native(),
            onpointerdown: {
                let tip = tip.clone();
                move |_| tip.press()
            },
            onmouseover: {
                let tip = tip.clone();
                move |event| tip.over(&event)
            },
            onmounted: {
                let tip = tip.clone();
                move |event| tip.mounted(&event)
            },
            "data-selected": selected_word(selected),
            "data-thumb": under,
            "data-availability": enabled.slug(),
            "data-pressed": if live { pressing.attr() } else { None },
            "aria-disabled": enabled.aria_disabled(),
            disabled: disabled(if group == Availability::Enabled { enabled } else { group }),
            onmousedown: move |event| {
                on_mouse_down(&event);
                pressing.pointer_down(&event);
            },
            onmouseleave: {
                let tip = tip.clone();
                move |_| {
                    tip.out();
                    pressing.released();
                }
            },
            onmouseup: move |_| pressing.released(),
            onblur: move |_| pressing.released(),
            onkeyup: move |_| pressing.released(),
            onkeydown: move |event| {
                if live && activates(&event, ActivationKeys::SpaceOnly) {
                    event.prevent_default();
                    event.stop_propagation();
                    pressing.key_down(&event, ActivationKeys::SpaceOnly);
                    onpick.call(Touch::from_event(&event));
                }
            },
            onclick: move |event| {
                if live {
                    onpick.call(Touch::from_event(&event));
                }
            },
            if let Some(source) = choice.icon {
                span { class: "ds-segmented-icon",
                    IconView { source, size: glyph_size(size) }
                }
            }
            span { class: "ds-segmented-label", {text(&choice.label)} }
        }
        {tip.surface()}
    }
}

#[cfg(test)]
mod tests {
    use super::{Tracking, rove_to};
    use crate::stack::roving::{Edge, Rove, Step};
    use ui_core::vocab::Availability::{Disabled as D, Enabled as E};

    #[test]
    fn the_arrows_skip_a_disabled_segment_and_stop_at_the_ends() {
        // (availability, from, rove, to)
        let cases: &[(&[_], usize, Rove, Option<usize>)] = &[
            (&[E, E, E], 0, Rove::Step(Step::Down), Some(1)),
            (&[E, D, E], 0, Rove::Step(Step::Down), Some(2)),
            (&[E, E, E], 2, Rove::Step(Step::Down), None),
            (&[E, E, E], 0, Rove::Step(Step::Up), None),
            (&[E, E, E], 1, Rove::Edge(Edge::Last), Some(2)),
            (&[E, E, E], 2, Rove::Edge(Edge::Last), None),
        ];
        for &(live, from, rove, want) in cases {
            assert_eq!(rove_to(live, from, rove), want, "{live:?} {from} {rove:?}");
        }
    }

    #[test]
    fn each_tracking_selects_as_it_says() {
        // (tracking, value, selected)
        let cases = [
            (Tracking::SelectOne(1), 1, true),
            (Tracking::SelectOne(1), 2, false),
            (Tracking::SelectAny(vec![1, 3]), 3, true),
            (Tracking::SelectAny(vec![1, 3]), 2, false),
            (Tracking::Momentary, 1, false),
        ];
        for (tracking, value, want) in cases {
            assert_eq!(tracking.selects(&value), want, "{tracking:?} {value}");
        }
    }
}
