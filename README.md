# Bardo UI

The Bardo desktop's UI library: a Dioxus design system rendered by Blitz, with its test harness,
lints and conformance suite, and the small base crates it and the desktop share. Bardo's apps
(Files, Settings, Mail, Anyview and the rest) and the desktop shell build on it.

Split out of [Bardo-DE/bardo](https://github.com/Bardo-DE/bardo) on 2026-12-13 with its history.

## Layout

- `crates/ui/`: the library. Start with `crates/ui/README.md`, `CONSUMING.md` and `ARCHITECTURE.md`.
  - `ui-core`, `ui-style`, `ui-motion`, `ui-behaviour`: tokens, styles, motion and headless behaviour.
  - `ui-components`: the components and their stylesheets; `ui-spaces` adds the optional Spaces kit.
  - `ui-blitz`: runs a Dioxus app in a Blitz window; `ui-shell` is the app frame.
  - `ui-harness`, `ui-conformance`, `ui-lint`, `ui-gallery`: tests, the component suite, CSS lints, the gallery.
  - `ui-settings-page`, `ui-helpers`, `ui-emoji`, `ui-host-hooks`.
- `crates/blitz-embed/`: embedding one Blitz document in another.
- `crates/base/`, `crates/keymap/keymap`, `crates/settings/settings-types*`: base crates shared with the desktop.

## Using it

Depend on the crates by git tag, and copy the `[patch.crates-io]` block of this repository's
`Cargo.toml` into your workspace so the forks match (see `FORKS.md`):

```toml
ui-components = { git = "https://github.com/Bardo-DE/ui", tag = "v0.1.0" }
```

## Working on it

`scripts/gate.sh` is the check every change passes: formatting, clippy with warnings denied, the
tests (each in a throwaway home with no session bus), the doc tests and cargo-deny.

Licensed under MIT or Apache-2.0, at your option.
