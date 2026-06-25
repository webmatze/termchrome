<div align="center">

# 🖥️ termchrome

### Google Chrome — recreated in your terminal. Every page rendered as ASCII.

[![Rust](https://img.shields.io/badge/rust-2024-orange?logo=rust)](https://www.rust-lang.org)
[![Built with ratatui](https://img.shields.io/badge/TUI-ratatui-blueviolet)](https://ratatui.rs)
[![Powered by Chromium](https://img.shields.io/badge/engine-headless%20Chrome-4285F4?logo=googlechrome&logoColor=white)](https://github.com/rust-headless-chrome/rust-headless-chrome)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](#-license)
[![Tests](https://img.shields.io/badge/tests-passing-brightgreen.svg)](#-testing)

*A real browser engine. Real HTML, CSS, and JavaScript. Real tabs.*
*Rendered as truecolor half-blocks, inside a TTY.*

</div>

---

```
┌──────────────────────────────────────────────────────────────────────────┐
│  Example Domain          │  Hacker News             │  + │                 │
├──────────────────────────────────────────────────────────────────────────┤
│  ◀  ▶  ⟳   https://example.com                                             │
├──────────────────────────────────────────────────────────────────────────┤
│                                                                            │
│                  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄                          │
│                  █  Example Domain                █   ← real page,         │
│                  █                                █     screenshotted by   │
│                  █  This domain is for use in…    █     Chromium, painted  │
│                  █  [ More information… ]          █     as colored ▄▀     │
│                  ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀                          │
│                                                                            │
├──────────────────────────────────────────────────────────────────────────┤
│  🔗 https://www.iana.org/domains/example                                   │
└──────────────────────────────────────────────────────────────────────────┘
```

> **The twist:** termchrome doesn't reflow HTML into text like `lynx` or `w3m`.
> It drives a **real headless Chromium**, takes a **screenshot** of the live page,
> and paints those pixels into your terminal as **truecolor Unicode half-blocks**.
> If Chrome can render it, termchrome can show it — as ASCII.

<!-- Drop a recording here once captured:  ![demo](docs/demo.gif) -->

## ✨ Features

- 🌐 **Real rendering engine** — actual Chromium, so modern CSS/JS/layout Just Work.
- 🎨 **Truecolor ASCII** — pages painted with Unicode half-blocks; auto-upgrades to
  **kitty / sixel / iTerm2** inline-image protocols when your terminal supports them.
- 🗂️ **Tabs** — open, close, and switch between multiple pages, Chrome-style.
- 🔗 **Clickable links** — click a link *in the rendered page* to follow it. Pixel-exact.
- 🔍 **Smart omnibox** — type a URL to navigate, or anything else to Google it.
- 🖱️ **Mouse + keyboard** — click tabs, buttons, the address bar, and links; or drive it all from the keyboard.
- 🦀 **Self-contained** — one `cargo run`. No system libraries required (Chrome aside).

## 🚀 Quickstart

> **Prerequisites:** [Rust](https://rustup.rs) (2024 edition) and **Google Chrome / Chromium installed**
> (termchrome auto-discovers it — e.g. `/Applications/Google Chrome.app` on macOS).

```sh
git clone <your-repo-url> termchrome && cd termchrome

cargo run --release                              # → opens https://example.com
cargo run --release -- https://news.ycombinator.com
cargo run --release -- "best ascii art generator"   # not a URL? → Google search
```

### 🖼️ For the best picture

Use a graphics-capable terminal — **iTerm2**, **kitty**, **WezTerm**, or **Ghostty** —
and termchrome auto-detects the kitty / sixel / iTerm2 protocol for near-photographic
pages. Plain terminals (incl. macOS **Terminal.app**) fall back to 256-color
half-blocks: lower fidelity, same idea.

<details>
<summary>🌶️ Optional: <code>libchafa</code> for even richer rendering</summary>

The default build is pure-Rust and self-contained. For chafa-quality output (and a
crisp symbol / ASCII-art look):

```sh
brew install chafa
cargo run --release --features chafa
```
</details>

## ⌨️ Controls

| Key | Action | | Key | Action |
|---|---|---|---|---|
| `Ctrl`+`L` | focus address bar | | `Alt`+`←` / `Alt`+`→` | back / forward |
| `Enter` | navigate / search | | `Ctrl`+`R` / `F5` | reload |
| `Ctrl`+`T` | new tab | | `↑` `↓` `PgUp` `PgDn` `Space` | scroll |
| `Ctrl`+`W` | close tab | | `q` / `Ctrl`+`C` | quit |
| `Ctrl`+`Tab` / `Shift`+`Tab` | next / prev tab | | | |

🖱️ **Mouse:** click tabs and `+`, the `◀ ▶ ⟳` buttons, the address bar, and **links in the page**.
Hover a link to preview its URL in the status bar.

## 🧠 How it works

```
        ┌──────────────── UI thread ────────────────┐        ┌──── Engine thread ────┐
        │  ratatui + crossterm event loop            │        │  headless_chrome      │
 keys ─▶│   • tab strip · omnibox · page · status    │  cmd   │   • new tab / navigate│
mouse ─▶│   • decode PNG → ratatui-image protocol    │ ─────▶ │   • screenshot        │
        │   • map click → link rect → navigate       │ ◀───── │   • extract link rects│
        │                                            │  evt   │     via DevTools/JS   │
        └────────────────────────────────────────────┘        └───────────────────────┘
              one render thread, never touches Chrome              one Chrome thread
```

All Chrome interaction lives on a dedicated thread; the UI thread only ever sees plain
data (PNG bytes, link rectangles, strings) over channels.

**The pixel-exact trick:** the headless viewport is sized to *exactly*
`columns × cell_width` by `rows × cell_height` pixels — so **one terminal cell = one
pixel block**. A click on a cell maps straight back to the link rectangle under it
(captured with `getBoundingClientRect`). No fuzzy math, no guessing.

## 🧱 Built with

| Concern | Crate |
|---|---|
| Headless Chrome (DevTools Protocol) | [`headless_chrome`](https://crates.io/crates/headless_chrome) |
| Terminal UI & input | [`ratatui`](https://crates.io/crates/ratatui) + [`crossterm`](https://crates.io/crates/crossterm) |
| Image → terminal (half-blocks · sixel · kitty · iTerm2) | [`ratatui-image`](https://crates.io/crates/ratatui-image) |
| PNG decoding | [`image`](https://crates.io/crates/image) |

## 🧪 Testing

```sh
cargo test                                      # unit + offscreen-render + event-wiring tests
cargo test --test engine_smoke -- --ignored     # real Chrome, end-to-end (needs network)
```

- **Unit** — omnibox URL/search heuristic, cell↔pixel mapping, link hit-testing.
- **`tests/render_smoke.rs`** — PNG → half-blocks painted into an offscreen buffer.
- **`tests/app_events.rs`** — synthetic keys & clicks emit the right engine commands.
- **`tests/engine_smoke.rs`** — launches real Chrome, loads a page, screenshots, extracts links.

## 🗺️ Roadmap

- [ ] In-page text input & button clicks (forms)
- [ ] Incremental scrolling without a full re-screenshot
- [ ] History panel, bookmarks, and a real new-tab page
- [ ] `--mono` retro green-screen / pure-ASCII mode
- [ ] Find-in-page

## 🤝 Contributing

Issues and PRs welcome. `cargo test` and `cargo clippy --all-targets` should stay green.

## 📄 License

Licensed under the **MIT License** — see [`LICENSE`](LICENSE).

<details>
<summary>Licensing notes (dependency audit)</summary>

Everything compiled **into the binary** is permissively licensed
(MIT / Apache-2.0 / BSD / ISC / Zlib / Unicode); dual-licensed crates are used under
their permissive option. A few details worth knowing:

- **`auto_generate_cdp` is GPL-3.0, but build-time only.** It's a `[build-dependencies]`
  code generator (pulled by `headless_chrome`) that emits the DevTools type definitions
  at compile time. It is **not linked into the binary**, and its generated output —
  struct definitions derived from the BSD-licensed Chrome DevTools protocol — carries no
  GPL notice. This is the standard "GPL build tool" situation (à la `bison`/`gcc`), and
  it's why `headless_chrome` itself ships as MIT.
- **Chrome is driven out-of-process** over the DevTools Protocol — not bundled or linked.
- **The optional `chafa` feature** (off by default) *dynamically* links LGPL-3.0
  `libchafa`. Dynamic linking keeps that LGPL-compatible; the default build has no chafa.

</details>

---

<div align="center">
<sub>Made for the joy of watching the modern web squeeze itself through a grid of <code>▄▀</code>.</sub>
</div>
