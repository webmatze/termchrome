//! termchrome — Google Chrome, recreated in a terminal with ASCII-rendered pages.
//!
//! Pages are rendered by driving a real headless Chrome via the DevTools
//! Protocol, screenshotting each page, and painting the screenshot into the
//! terminal as truecolor Unicode half-blocks (via `ratatui-image`). The UI is a
//! Chrome-style shell (tab strip, omnibox, toolbar, status bar) built with
//! `ratatui` + `crossterm`.

pub mod app;
pub mod engine;
pub mod js;
pub mod model;
pub mod net;
pub mod render;
pub mod ui;
