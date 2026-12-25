//! A submenu: a panel of `items` placed right of its parent panel (left when it would cross the
//! edge), its first row level with the parent row, opening with no animation (design/13 section
//! 13.3.4). It floats on the menu layer without joining the layer stack: its menu's layer takes
//! Escape and the outside click, and it closes with its parent.

use crate::components::lists::item_id::use_items_id;
use crate::components::menus::alive::use_alive;
use crate::components::menus::item::item::MenuItem;
use crate::components::menus::menu::blink::Blink;
use crate::components::menus::menu::choices::choices;
use crate::components::menus::menu::cursor::MenuCursor;
use crate::components::menus::menu::decide::{Decision, Level};
use crate::components::menus::menu::keys::keep_tab;
use crate::components::menus::menu::panel::Panel;
use crate::components::menus::menu::pick::Picked;
use crate::components::menus::menu::placement::MENU_INSET;
use crate::components::menus::menu::scrolling::{use_in_view, use_scrolling};
use crate::components::menus::menu::tracker::{Via, use_tracker};
use crate::components::overlays::popover::{Stacking, layer_slug, position_style, use_float};
use crate::host::measure::MountedRef;
use crate::keys::use_keys;
use crate::stack::menu_track::types::MenuTiming;
use dioxus::prelude::*;
use ui_core::geometry::{
    placement::{Align, Placement, Side},
    units::{Point, Px, Rect},
};
use ui_style::tokens::layer::ZLayer;

/// How far a submenu sits from its parent panel (design/13 section 13.3.4: "gap 2").
const SUB_GAP: Px = Px(2.0);

/// A submenu of `items` at `depth`, opened `via` the pointer or the keyboard.
#[component]
pub(crate) fn SubMenu<T: Clone + PartialEq + 'static>(
    anchor: Rect,
    ancestors: Vec<(Px, Px)>,
    via: Via,
    items: Vec<MenuItem<T>>,
    timing: MenuTiming,
    depth: u8,
    blink: Blink,
    onpick: EventHandler<Picked<T>>,
    onback: EventHandler<()>,
    onhover: EventHandler<Point>,
    onplaced: EventHandler<Rect>,
) -> Element {
    let float = use_float(ZLayer::Menu, Stacking::Passive);
    let tracker = use_tracker(timing, MENU_INSET);
    // Opened by the keyboard (Right, Enter), it opens on its first choice, as a key moves into it;
    // opened by the pointer, on nothing.
    use_hook(|| {
        if via == Via::Keyboard {
            tracker.select(0);
        }
    });
    let scrolling = use_scrolling();
    let pointed = use_hook(|| CopyValue::new(None::<usize>));
    let alive = use_alive();
    let (keyed, opened) = (alive.clone(), alive.clone());
    // `anchor` has the parent panel's left and width.
    let mut chain = ancestors.clone();
    chain.push((anchor.left(), anchor.right()));
    let ids = use_items_id();
    let panel = Panel {
        ids,
        ancestors: chain.clone(),
        tracker,
        choices: choices(&items),
        level: Level::Sub,
        depth,
        blink,
        keymap: use_keys(),
        onpick,
        onhover: Some(onhover),
        onitem: None,
        onrelease: None,
        cursor: MenuCursor::Auto,
        on_active: None,
        alive,
    };
    let want = Placement::new(Side::Right, Align::Start);
    let mut at = float.origin(Some(anchor), want, SUB_GAP);
    let mut placed = float.placed(Some(anchor), want, SUB_GAP);
    if let (Some(rect), Some(bounds)) = (placed.as_mut(), float.bounds())
        && let Some(left) = clear_of(&chain, rect.size.width, bounds, SUB_GAP)
    {
        at.x = left - bounds.left();
        rect.origin.x = left;
    }
    let mut reported = use_signal(|| None::<Rect>);
    use_effect(use_reactive!(|placed| {
        if placed.is_some() && *reported.peek() != placed {
            reported.set(placed);
            if let Some(rect) = placed {
                onplaced.call(rect);
            }
        }
    }));
    use_in_view(&tracker, panel.current(), pointed);
    let body = scrolling.frame(&tracker, panel.body(&items));
    let child = panel.submenu(timing);
    let probe = float.surface();
    let active_item = panel.active_item();
    let key_panel = panel.clone();
    let hover = panel.clone();
    let leave = panel.clone();
    float.show(
        rsx! {
            div {
                class: "ds-popover ds-menu",
                "data-elevation": "pop",
                "data-layer": layer_slug(ZLayer::Menu),
                "data-depth": "{depth}",
                role: "menu",
                "aria-activedescendant": active_item,
                "data-presence": "present",
                tabindex: "-1",
                                style: if placed.is_some() && probe.rect().is_some_and(|rect| rect.size.width.0 > 0.0) {
                    position_style(at)
                } else {
                    format!("{};visibility:hidden", position_style(at))
                },
                onmounted: move |event| {
                    opened.run(|| {
                        let element = event.data();
                        tracker.panel_mounted(MountedRef(std::rc::Rc::clone(&element)));
                        probe.on_mounted(event);
                        if via == Via::Keyboard {
                            crate::focus::soon::focus_soon(element);
                        }
                    });
                },
                onmousemove: move |event| hover.hovered(&event),
                onmouseleave: move |event| leave.left(&event),
                onkeydown: move |event| {
                    keyed.run(|| {
                        keep_tab(&event);
                        if key_panel.key(&event) == Decision::Back {
                            onback.call(());
                        }
                    });
                },
                {body}
            }
        },
        EventHandler::new(move |()| onback.call(())),
    );
    rsx! {
        {child}
    }
}

/// Where a submenu `width` wide stands clear of every panel in `chain` (its parent last) and
/// inside `bounds`: right of its parent, else left of it, else left or right of the whole chain.
/// `None` when there is no such room, and the plain placement beside the parent stands.
fn clear_of(chain: &[(Px, Px)], width: Px, bounds: Rect, gap: Px) -> Option<Px> {
    let &(left, right) = chain.last()?;
    let first = chain.iter().map(|panel| panel.0.0).fold(left.0, f32::min);
    let last = chain.iter().map(|panel| panel.1.0).fold(right.0, f32::max);
    [
        right.0 + gap.0,
        left.0 - gap.0 - width.0,
        first - gap.0 - width.0,
        last + gap.0,
    ]
    .into_iter()
    .find(|&at| {
        at >= bounds.left().0
            && at + width.0 <= bounds.right().0
            && chain
                .iter()
                .all(|panel| at + width.0 <= panel.0.0 || at >= panel.1.0)
    })
    .map(Px)
}

#[cfg(test)]
mod tests {
    use super::clear_of;
    use ui_core::geometry::units::{Point, Px, Rect, Size};

    #[test]
    fn a_third_panel_never_covers_the_first_when_there_is_room_elsewhere() {
        let bounds = Rect {
            origin: Point::default(),
            size: Size {
                width: Px(800.0),
                height: Px(600.0),
            },
        };
        let first = (Px(300.0), Px(500.0));
        let second = (Px(502.0), Px(700.0));
        // No room right of the second, and left of it is the first: left of both.
        assert_eq!(
            clear_of(&[first, second], Px(200.0), bounds, Px(2.0)),
            Some(Px(98.0))
        );
        assert_eq!(
            clear_of(&[first], Px(200.0), bounds, Px(2.0)),
            Some(Px(502.0))
        );
        assert_eq!(clear_of(&[first, second], Px(400.0), bounds, Px(2.0)), None);
    }
}
