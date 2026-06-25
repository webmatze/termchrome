//! Application state and event handling: the bridge between terminal input,
//! the tab model, and the browser-engine thread.

use std::sync::mpsc::Sender;

use crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;
use ratatui_image::picker::Picker;

use crate::engine::protocol::{EngineCommand, EngineEvent, TabId};
use crate::model::link;
use crate::model::tab::TabManager;
use crate::net::omnibox;
use crate::render::coords::{self, CellSize};
use crate::render::screenshot;
use crate::ui::layout::{self, Regions};

/// Fallback viewport if a command is issued before the first layout pass.
const DEFAULT_VIEWPORT: (u32, u32) = (1024, 768);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Omnibox,
}

pub struct App {
    pub tabs: TabManager,
    pub mode: Mode,
    pub omnibox: String,
    pub status: String,
    pub hover_url: Option<String>,
    pub cell: CellSize,
    pub picker: Picker,
    pub regions: Regions,
    pub cmd_tx: Sender<EngineCommand>,
    pub should_quit: bool,
    /// A fatal engine error to print after the terminal is restored.
    pub fatal: Option<String>,
    home: String,
    started: bool,
    last_viewport: (u32, u32),
}

impl App {
    pub fn new(cmd_tx: Sender<EngineCommand>, picker: Picker, home: &str) -> Self {
        let cell = CellSize::new(picker.font_size().width, picker.font_size().height);
        Self {
            tabs: TabManager::new(home),
            mode: Mode::Normal,
            omnibox: String::new(),
            status: "Starting…".to_string(),
            hover_url: None,
            cell,
            picker,
            regions: Regions::default(),
            cmd_tx,
            should_quit: false,
            fatal: None,
            home: home.to_string(),
            started: false,
            last_viewport: (0, 0),
        }
    }

    /// Recompute layout for the current terminal size and, on the first pass,
    /// kick off the initial page load; on later passes, react to resizes.
    pub fn tick_layout(&mut self, area: Rect) {
        self.regions = layout::compute(area, self.tabs.tabs.len());
        let page = self.regions.page;
        let (vw, vh) = coords::viewport_pixels(page.width, page.height, self.cell);
        if vw == 0 || vh == 0 {
            return;
        }
        if !self.started {
            self.started = true;
            self.last_viewport = (vw, vh);
            let id = self.tabs.active_id();
            let url = self.tabs.active().url.clone();
            let _ = self.cmd_tx.send(EngineCommand::NewTab { id, url, vw, vh });
        } else if (vw, vh) != self.last_viewport {
            self.last_viewport = (vw, vh);
            self.refresh_active();
        }
    }

    pub fn apply_engine_event(&mut self, ev: EngineEvent) {
        match ev {
            EngineEvent::LoadStarted { id, .. } => {
                if let Some(t) = self.tabs.by_id_mut(id) {
                    t.loading = true;
                    t.error = None;
                }
                self.status = "Loading…".to_string();
            }
            EngineEvent::Rendered(pr) => {
                let picker = &self.picker;
                if let Some(t) = self.tabs.by_id_mut(pr.id) {
                    match screenshot::decode_png(&pr.png) {
                        Ok(img) => {
                            t.image = Some(picker.new_resize_protocol(img));
                            t.error = None;
                        }
                        Err(e) => t.error = Some(format!("could not render screenshot: {e}")),
                    }
                    t.url = pr.url;
                    t.title = pr.title;
                    t.scroll_y = pr.scroll_y;
                    t.page_height = pr.page_height;
                    t.viewport_h = pr.viewport_h;
                    t.links = pr.links;
                    t.loading = false;
                }
                self.status = "Done".to_string();
            }
            EngineEvent::Error { id, message } => {
                if id == 0 {
                    self.fatal = Some(message.clone());
                    self.should_quit = true;
                }
                if let Some(t) = self.tabs.by_id_mut(id) {
                    t.loading = false;
                    t.error = Some(message);
                }
                self.status = "Error".to_string();
            }
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        match self.mode {
            Mode::Omnibox => self.handle_key_omnibox(key),
            Mode::Normal => self.handle_key_normal(key),
        }
    }

    fn handle_key_omnibox(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => self.mode = Mode::Normal,
            KeyCode::Enter => self.submit_omnibox(),
            KeyCode::Backspace => {
                self.omnibox.pop();
            }
            KeyCode::Char('u') if ctrl => self.omnibox.clear(),
            KeyCode::Char(c) if !ctrl => self.omnibox.push(c),
            _ => {}
        }
    }

    fn handle_key_normal(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            KeyCode::Char('l') if ctrl => self.focus_omnibox(),
            KeyCode::Char('t') if ctrl => self.new_tab(),
            KeyCode::Char('w') if ctrl => self.close_active_tab(),
            KeyCode::Char('r') if ctrl => self.reload(),
            KeyCode::Char('c') if ctrl => self.should_quit = true,
            KeyCode::Char('q') if !ctrl => self.should_quit = true,
            KeyCode::F(5) => self.reload(),
            KeyCode::Tab if ctrl => {
                self.tabs.next();
                self.refresh_active();
            }
            KeyCode::BackTab => {
                self.tabs.prev();
                self.refresh_active();
            }
            KeyCode::Left if alt => self.back(),
            KeyCode::Right if alt => self.forward(),
            KeyCode::Char('[') if ctrl => self.back(),
            KeyCode::Char(']') if ctrl => self.forward(),
            KeyCode::Down => self.scroll(self.line_px()),
            KeyCode::Up => self.scroll(-self.line_px()),
            KeyCode::PageDown | KeyCode::Char(' ') => self.scroll(self.page_px()),
            KeyCode::PageUp => self.scroll(-self.page_px()),
            KeyCode::Home => self.scroll(-1.0e7),
            KeyCode::End => self.scroll(1.0e7),
            _ => {}
        }
    }

    pub fn handle_mouse(&mut self, m: MouseEvent) {
        let (col, row) = (m.column, m.row);
        match m.kind {
            MouseEventKind::Down(MouseButton::Left) => self.handle_click(col, row),
            MouseEventKind::ScrollDown if layout::contains(self.regions.page, col, row) => {
                self.scroll(self.line_px())
            }
            MouseEventKind::ScrollUp if layout::contains(self.regions.page, col, row) => {
                self.scroll(-self.line_px())
            }
            MouseEventKind::Moved => self.hover_url = self.link_at(col, row),
            _ => {}
        }
    }

    fn handle_click(&mut self, col: u16, row: u16) {
        let r = self.regions.clone();
        for (i, rect) in r.tabs.iter().enumerate() {
            if layout::contains(*rect, col, row) {
                self.tabs.select(i);
                self.refresh_active();
                return;
            }
        }
        if layout::contains(r.new_tab, col, row) {
            self.new_tab();
        } else if layout::contains(r.back, col, row) {
            self.back();
        } else if layout::contains(r.forward, col, row) {
            self.forward();
        } else if layout::contains(r.reload, col, row) {
            self.reload();
        } else if layout::contains(r.omnibox, col, row) {
            self.focus_omnibox();
        } else if layout::contains(r.page, col, row)
            && let Some(href) = self.link_at(col, row)
        {
            self.navigate_active(&href);
        }
    }

    /// The link under a terminal cell, if any (page coords -> viewport pixels).
    fn link_at(&self, col: u16, row: u16) -> Option<String> {
        let page = self.regions.page;
        if !layout::contains(page, col, row) {
            return None;
        }
        let (px, py) = coords::cell_to_pixel(col - page.x, row - page.y, self.cell);
        link::hit_test(&self.tabs.active().links, px, py).map(|l| l.href.clone())
    }

    fn focus_omnibox(&mut self) {
        self.mode = Mode::Omnibox;
        self.omnibox = self.tabs.active().url.clone();
    }

    fn submit_omnibox(&mut self) {
        if let Some(url) = omnibox::resolve(&self.omnibox) {
            self.navigate_active(&url);
        }
        self.mode = Mode::Normal;
    }

    fn navigate_active(&mut self, url: &str) {
        let id = self.tabs.active_id();
        self.set_loading(id);
        let _ = self.cmd_tx.send(EngineCommand::Navigate { id, url: url.to_string() });
    }

    fn new_tab(&mut self) {
        let id = self.tabs.open(&self.home);
        let (mut vw, mut vh) = self.last_viewport;
        if vw == 0 || vh == 0 {
            (vw, vh) = DEFAULT_VIEWPORT;
        }
        let _ = self.cmd_tx.send(EngineCommand::NewTab {
            id,
            url: self.home.clone(),
            vw,
            vh,
        });
    }

    fn close_active_tab(&mut self) {
        match self.tabs.close(self.tabs.active) {
            Some(id) => {
                let _ = self.cmd_tx.send(EngineCommand::CloseTab { id });
                self.refresh_active();
            }
            None => self.should_quit = true,
        }
    }

    fn reload(&mut self) {
        let id = self.tabs.active_id();
        self.set_loading(id);
        let _ = self.cmd_tx.send(EngineCommand::Reload { id });
    }

    fn back(&mut self) {
        let id = self.tabs.active_id();
        self.set_loading(id);
        let _ = self.cmd_tx.send(EngineCommand::Back { id });
    }

    fn forward(&mut self) {
        let id = self.tabs.active_id();
        self.set_loading(id);
        let _ = self.cmd_tx.send(EngineCommand::Forward { id });
    }

    fn scroll(&mut self, dy: f64) {
        let id = self.tabs.active_id();
        let _ = self.cmd_tx.send(EngineCommand::Scroll { id, dy });
    }

    /// Re-render the active tab at the current viewport size.
    fn refresh_active(&mut self) {
        let (vw, vh) = self.last_viewport;
        if vw == 0 || vh == 0 {
            return;
        }
        let id = self.tabs.active_id();
        let _ = self.cmd_tx.send(EngineCommand::SetViewport { id, vw, vh });
    }

    fn set_loading(&mut self, id: TabId) {
        if let Some(t) = self.tabs.by_id_mut(id) {
            t.loading = true;
            t.error = None;
        }
    }

    fn line_px(&self) -> f64 {
        self.cell.h as f64 * 3.0
    }

    fn page_px(&self) -> f64 {
        (self.regions.page.height as f64 * self.cell.h as f64 * 0.9).max(self.cell.h as f64)
    }
}
