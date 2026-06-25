//! UI-side per-tab state (distinct from the engine's headless `Tab`).

use ratatui_image::protocol::StatefulProtocol;

use crate::engine::protocol::TabId;
use crate::model::link::LinkRect;

pub struct Tab {
    pub id: TabId,
    /// URL shown in the omnibox (the committed page URL).
    pub url: String,
    pub title: String,
    pub loading: bool,
    pub scroll_y: f64,
    pub page_height: f64,
    pub viewport_h: f64,
    pub links: Vec<LinkRect>,
    /// The rendered page image, ready to paint. `None` until the first render.
    pub image: Option<StatefulProtocol>,
    pub error: Option<String>,
}

impl Tab {
    pub fn new(id: TabId, url: String) -> Self {
        Self {
            id,
            url,
            title: "New Tab".to_string(),
            loading: true,
            scroll_y: 0.0,
            page_height: 0.0,
            viewport_h: 0.0,
            links: Vec::new(),
            image: None,
            error: None,
        }
    }

    /// Best label for the tab strip: the title, falling back to the URL.
    pub fn label(&self) -> &str {
        if self.title.trim().is_empty() {
            &self.url
        } else {
            &self.title
        }
    }
}

/// Owns all open tabs and which one is active. Always holds at least one tab.
pub struct TabManager {
    pub tabs: Vec<Tab>,
    pub active: usize,
    next_id: TabId,
}

impl TabManager {
    pub fn new(home: &str) -> Self {
        Self {
            tabs: vec![Tab::new(1, home.to_string())],
            active: 0,
            next_id: 2,
        }
    }

    pub fn active(&self) -> &Tab {
        &self.tabs[self.active]
    }

    pub fn active_id(&self) -> TabId {
        self.tabs[self.active].id
    }

    pub fn by_id_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    /// Open a new tab loading `url`, make it active, and return its id.
    pub fn open(&mut self, url: &str) -> TabId {
        let id = self.next_id;
        self.next_id += 1;
        self.tabs.push(Tab::new(id, url.to_string()));
        self.active = self.tabs.len() - 1;
        id
    }

    /// Close the tab at `index`. Returns the closed tab's id, or `None` if this
    /// is the last tab (callers should treat that as "quit").
    pub fn close(&mut self, index: usize) -> Option<TabId> {
        if self.tabs.len() <= 1 || index >= self.tabs.len() {
            return None;
        }
        let id = self.tabs.remove(index).id;
        if self.active >= self.tabs.len() {
            self.active = self.tabs.len() - 1;
        }
        Some(id)
    }

    pub fn select(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.active = index;
        }
    }

    pub fn next(&mut self) {
        if !self.tabs.is_empty() {
            self.active = (self.active + 1) % self.tabs.len();
        }
    }

    pub fn prev(&mut self) {
        let n = self.tabs.len();
        if n > 0 {
            self.active = (self.active + n - 1) % n;
        }
    }
}
