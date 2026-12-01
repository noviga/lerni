# AGENTS.md

Guidance for AI coding agents working in this repository.

## Project Overview

Lerni is a content framework for building educational materials — slides, cards, and slideshows — in Rust, compiled to WebAssembly and rendered client-side as SVG. It is built on Leptos (CSR mode) and wasm-bindgen.

- Language: Rust, edition 2024
- Compile target: `wasm32-unknown-unknown` (client-side only; there is no server code and no SSR)
- UI: Leptos `view!` macros; output is SVG inside a fixed 1920×1080 viewBox, scaled to fit the browser window
- Styling of the surrounding page: Bulma CSS + Font Awesome (static assets committed under `dist/`)
- License: MIT

## Repository Layout

```
src/
  lib.rs           Crate root; re-exports all public modules. #![warn(missing_docs)]
  frame.rs         Frame/SvgFrame geometry and the frames-stack context
  properties.rs    Re-exports Align, VAlign, Color, Flip
  properties/      align.rs, color.rs, flip.rs
  widgets.rs       Widget re-exports, Size enum, internal signals, calc_width()
  widgets/         Button, Column, Grid, Image, Label, Row, Slide, SlideShow, Space, Stack, Svg, Text
  into_strings.rs  IntoStrings impls for &str/String tuples (arity 1–16), used by Text
  utils.rs         start(), is_active_slide(), key codes (keys module)
examples/          One .rs file per example; each is a cdylib with #[wasm_bindgen(start)]
scripts/examples.sh  Builds all examples to wasm and runs wasm-bindgen into dist/
dist/              Static site served by `make serve`; generated .js/.wasm are gitignored
Makefile           All developer commands
```

`Cargo.lock` is gitignored (library crate). Static assets under `dist/` (`index.html` pages, `css/`, `img/`, `webfonts/`) are committed; the wasm-bindgen output (`*.js`, `*.wasm`) is not.

## Commands

| Command                       | Purpose                                                        |
| ----------------------------- | -------------------------------------------------------------- |
| `make examples`               | Build all examples (debug) into `dist/`                        |
| `make examples-release`       | Build all examples (release) — what CI runs                    |
| `make serve`                  | Build examples, then serve `dist/` at http://localhost:8000    |
| `make all`                    | `cargo build --release`                                        |
| `make test`                   | `cargo t -r` (test in release mode; no tests exist yet)        |
| `make fmt` / `make fmt-check` | rustfmt                                                        |
| `make fmt-leptos`             | leptosfmt over `src/` and `examples/` (formats `view!` macros) |
| `make linter`                 | clippy, `-D warnings` (except `derive_partial_eq_without_eq`)  |
| `make pre-commit`             | fmt + fmt-leptos + linter + test — run before every commit     |
| `make doc` / `make doc-open`  | Build/open rustdoc                                             |
| `make prepare`                | Install wasm32 target and wasm-bindgen-cli                     |

Prerequisites (see `README.md`): Rust with the `wasm32-unknown-unknown` target, `wasm-bindgen-cli`, and `leptosfmt`. The `wasm-bindgen-cli` version must match the `wasm-bindgen` dependency version in `Cargo.toml` (currently 0.2.126; CI pins the same version). `wasm-opt` is listed in the README but is not currently invoked by any build script.

`cargo t` and `cargo b` (as used in the Makefile) resolve to `cargo test` / `cargo build` with recent Cargo versions; if your environment lacks them, run the full subcommands.

## Architecture

### Rendering model

Every widget renders SVG elements. A `Slide` renders an `<svg viewBox="0 0 W H">` (default 1920×1080) inside a Bulma 16:9 `figure`, so the whole slide scales with the window. All widget coordinates are **viewBox pixels**, not screen pixels. To convert mouse coordinates, divide by the rendered client size — see `SvgFrame` (provided as context by `Slide`'s mousemove handler) and the click handlers in `Slide` and `Text`.

`lerni::start(Component)` mounts the root component to `<body>`.

### Frame-based layout

Layout is not CSS-based; geometry flows through a frames stack in Leptos context:

- `Slide` seeds the stack via `provide_frame(Frame { width, height })`.
- Every widget begins with `let f = use_frame();` — it pops a `Frame { x, y, width, height }` from the shared stack.
- Containers (`Row`, `Column`, `Grid`, `Stack`) compute one frame per child and push them onto the stack **in reverse order** via `use_frames()`, so that children pop their frames in forward order.
- `Space` pops and discards a frame (used to skip a cell).
- Any new layout container must follow this push-reversed/pop-forward convention, otherwise children will be laid out against the wrong geometry.

### Slideshows and context signals

`SlideShow` provides, via Leptos context:

- `RefreshSignal` — pulsed by the ⟳ control-panel button; an active `Slide` re-runs its `on_refresh` callback.
- `PointerSignal` — toggles the orange pointer circle. Its absence is also how `Slide` detects standalone usage (outside a slideshow, `Slide` installs its own resize handling).
- A panels queue (`Arc<Mutex<VecDeque<AnyView>>>`) — each `Slide`'s optional `panel` prop is collected there and rendered in the control panel.

`SlideShow` handles arrow-key navigation and vertical pagination (max 6 numbered page buttons; use `<SlideSet>` slots when there are more than 16 slides).

`is_active_slide(node_ref)` checks the slide's parent for the `hidden` attribute — use it to scope keyboard handlers to the currently visible slide (see the examples).

### Notable widgets

- `Slide` — props include `background_color`, `background_image`, `blur: Signal<bool>`, `on_click(x, y)` (viewBox coords), `on_refresh`, `panel`, `node_ref`.
- `Text` — multi-line wrapped text measured with an offscreen canvas 2D context (`measure_text`); layout is computed once at init, not reactively. `font_size` defaults to auto-fit (0 → grow until the frame is filled). Reading-trainer features: `words_read` / `word_count` / `letters_read` / `letters_total` (passed as `RwSignal<usize>` props, set by the widget), `lattice`, `reverse_words`, `shuffle_letters`, `erase_top` / `erase_bottom`, and click-to-reveal. Sentences come from children (tuples of `&str`/`String` via `IntoStrings`, up to 16 elements) or repeated `<Strings>` slots.
- `Button` — clickable rounded rect with a `Label` inside; `rounded` makes it circular; `Align::Fill` / `VAlign::Fill` expand it to the frame.
- `Svg` / `SvgFile` — render inline SVG children or a file's contents (`include_str!`) with scale/flip; `Align::Fill` auto-scales to the frame.
- `Row`, `Column` — cells sized by count (`cols`/`rows`) or weighted `stretch` vector.
- Common props across widgets: `align`, `valign`, `visible: Signal<bool>`, `transition` (default `"all .3s"`), `background_color`, `border_width`/`border_color`, `spacing`, `padding`, `Size::Pixels`/`Size::Percent`.

### Examples pipeline

Each example is a standalone cdylib crate compiled for wasm and bound with `wasm-bindgen --target web --no-typescript` into `dist/<name>/`. The loader page `dist/<name>/index.html` imports the generated JS and is committed.

Static assets can be embedded at compile time: `include_str!("logo.svg")` for `SvgFile`, and `include!("logo.svg-rs")` (a file containing a `view!` macro body of SVG elements) for `Svg` children — see `examples/svg.rs`.

## Conventions

- **Docs**: `#![warn(missing_docs)]` — every public item, struct field, and enum variant needs a doc comment.
- **Formatting**: rustfmt plus leptosfmt for `view!` macros. Run `make pre-commit` (fmt, fmt-leptos, linter, test) before committing.
- **Lint gate**: clippy with `-D warnings`; `clippy::derive_partial_eq_without_eq` is allowed.
- **Module pattern**: add files under `src/widgets/` or `src/properties/`, then re-export them from `src/widgets.rs` / `src/properties.rs`.
- **Adding an example** requires all of:
  1. `examples/<name>.rs` ending with `#[wasm_bindgen(start)] pub fn main() { lerni::start(<Component>); }`
  2. A `[[example]]` entry with `crate-type = ["cdylib"]` in `Cargo.toml`
  3. The name added to the `EXAMPLES` list in `scripts/examples.sh`
  4. A committed loader page `dist/<name>/index.html` (copy an existing one and adjust paths/title)
  5. A link entry in `dist/index.html`
- **Dependencies**: keep `getrandom` (feature `wasm_js`) and `rand` (`default-features = false`, `thread_rng`) configured for wasm; `web-sys` features are enumerated in `Cargo.toml` — add the ones you use.
- **Changelog**: update `CHANGELOG.md` (Keep a Changelog format) for user-facing changes.
- **Commits**: Conventional Commits (`feat:`, `fix:`, `chore:`, …), one line only (no body); work lands on `master` via PRs.

## CI

- `.github/workflows/build.yml`: on PR/push to `master` — `make examples-release`; on push, `dist/` is deployed to GitHub Pages. The workflow pins the `wasm-bindgen-cli` version — keep it in sync with `Cargo.toml`.
- Dependabot: daily grouped updates for cargo and GitHub Actions.

Note: repository URLs are inconsistent across files (`noviga/lerni` in `Cargo.toml`/git remote, `lerni-platform/lerni` in README badges, `lerni-edu/lerni` in `dist/index.html` links). The actual origin is `github.com/noviga/lerni`.
