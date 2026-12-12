//! The gallery's root: a `Ds` drawn with the toolbar's axes, the toolbar, and the page.

use crate::axes::starting;
use crate::page::Page;
use crate::registry;
use crate::style;
use crate::toolbar::Toolbar;
use dioxus::prelude::*;
use ui_components::prelude::*;
use ui_components::root::chrome::Ground;

/// The gallery, starting from the axes this thread was handed (`crate::axes::start_with`).
#[expect(
    non_snake_case,
    reason = "a component: launch and snapshot name it like a type"
)]
pub fn App() -> Element {
    let axes = use_signal(starting);
    use_context_provider(|| axes);
    let now = axes();
    rsx! {
        Ds {
            // The root draws with the kits' sheet: ui-shell's app-facing parts (accounts, confirm,
            // helpers) and the Spaces.
            sheet: Some(crate::kit::stylesheet()),
            appearance: now.appearance(),
            look: now.look.clone(),
            material: now.material,
            blur: now.blur,
            // The page is the specimen sheet whatever material the toolbar picks: its root always
            // paints, and its components stay on paper.
            chrome: Some(RootChrome::Painted),
            ground: Some(Ground::Paper),
            AppStyle { css: style::CSS }
            div { class: "g-app",
                Toolbar {}
                div { class: "g-card",
                    PageBody { key: "{now.page.slug()}", page: now.page }
                }
            }
        }
    }
}

/// One page: its title, what it shows, and its body.
#[component]
fn PageBody(page: Page) -> Element {
    let entry = registry::entry(page);
    #[expect(non_snake_case, reason = "rendered as a component")]
    let Body = entry.body;
    rsx! {
        SectionHeader { title: entry.title }
        p { class: "g-lede", "{entry.lede}" }
        Body {}
    }
}
