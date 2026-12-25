# Forks

The library builds on four forks, pinned by commit in the root `Cargo.toml` (`[patch.crates-io]` and
`[workspace.dependencies]`). Each one carries a short list of changes over its upstream; each change
is meant to go upstream, and the fork is dropped once it has.

| Fork | Upstream | Pinned at | What it adds |
| --- | --- | --- | --- |
| [Bardo-DE/blitz](https://github.com/Bardo-DE/blitz) | DioxusLabs/blitz `5a130bcb4` | `ef40e66fd`, branch `mailo-2026-12` | Sub-document (iframe) focus, keyboard, wheel and drag chaining; `:focus-visible`; Enter follows a focused link; the box of inline elements and tab stops; input-method surrounding text and delete; key events with the unshifted key and modifiers; table cell sizing; text-overflow ellipsis; selection drag autoscroll; restyle on cancelled animations; out-of-flow paint order; a click only where both the press and the release were, and never on what is clipped away; wgpu backend choice. |
| [Bardo-DE/dioxus](https://github.com/Bardo-DE/dioxus) | DioxusLabs/dioxus `v0.8.0-alpha.4` | `58d4ea13d`, branch `mailo-2026-12` | One core fix: node placement scans see every in-flight diff frame. |
| [Bardo-DE/anyrender](https://github.com/Bardo-DE/anyrender) | DioxusLabs/anyrender `64aafca` | `6194c54f6`, branch `mailo-2026-12` | Every CSS filter function on the CPU and GPU renderers; GPU images larger than the texture limit are downscaled; a window renderer can be told which wgpu backends to probe. |
| [Bardo-DE/vello](https://github.com/Bardo-DE/vello) | linebender/vello `sparse-strips-v0.5.0` | `08e14126c`, branch `mailo-2026-12` | CSS filters as colour matrices (CPU, multi-threaded CPU, hybrid); bitmap glyphs (colour emoji) on the GPU renderer. |

`pdfrum` (PoHsuanLai/pdfrum) comes from a commit too: release 0.5.3 plus its anyrender port, moved
to anyrender 0.16.

To see a fork's changes: `gh api repos/Bardo-DE/<fork>/compare/<upstream-owner>:main...<pinned sha>`.

To move a pin, change the commit in every line that names the fork (all of a fork's crates must come
from one commit), run `cargo update -w`, and pass `scripts/gate.sh`. A Bardo app that uses this
library must pin the same commits, or its build will have two copies of each forked crate.
