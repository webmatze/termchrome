//! Messages exchanged between the UI thread and the browser-engine thread.

use crate::model::link::LinkRect;

pub type TabId = u64;

/// Commands sent UI -> engine.
#[derive(Debug, Clone)]
pub enum EngineCommand {
    /// Create a browser tab and load `url` at the given viewport pixel size.
    NewTab { id: TabId, url: String, vw: u32, vh: u32 },
    /// Navigate an existing tab to `url`.
    Navigate { id: TabId, url: String },
    Reload { id: TabId },
    Back { id: TabId },
    Forward { id: TabId },
    /// Resize the tab's viewport (terminal resized) and re-render.
    SetViewport { id: TabId, vw: u32, vh: u32 },
    /// Scroll by `dy` pixels (positive = down) and re-render.
    Scroll { id: TabId, dy: f64 },
    CloseTab { id: TabId },
    Shutdown,
}

/// A fully rendered page snapshot sent engine -> UI.
#[derive(Debug, Clone)]
pub struct PageRender {
    pub id: TabId,
    pub png: Vec<u8>,
    pub links: Vec<LinkRect>,
    pub title: String,
    pub url: String,
    pub scroll_y: f64,
    pub page_height: f64,
    pub viewport_h: f64,
}

/// Events sent engine -> UI.
#[derive(Debug, Clone)]
pub enum EngineEvent {
    LoadStarted { id: TabId, url: String },
    Rendered(PageRender),
    Error { id: TabId, message: String },
}
