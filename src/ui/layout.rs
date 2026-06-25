//! Deterministic layout of the Chrome shell into rectangles. Used both for
//! drawing and for mapping mouse clicks back to UI elements.

use ratatui::layout::Rect;

#[derive(Debug, Clone, Default)]
pub struct Regions {
    pub tabstrip: Rect,
    pub tabs: Vec<Rect>,
    pub new_tab: Rect,
    pub toolbar: Rect,
    pub back: Rect,
    pub forward: Rect,
    pub reload: Rect,
    pub omnibox: Rect,
    pub page: Rect,
    pub status: Rect,
}

/// Max width of a single tab in the strip.
pub const TAB_WIDTH: u16 = 24;
/// Width of the "+" new-tab button.
pub const NEW_TAB_WIDTH: u16 = 3;
/// Column where the omnibox begins (after the ◀ ▶ ⟳ buttons).
const OMNIBOX_X: u16 = 8;

pub fn compute(area: Rect, ntabs: usize) -> Regions {
    if area.width == 0 || area.height < 3 {
        return Regions::default();
    }

    let tabstrip = Rect::new(area.x, area.y, area.width, 1);
    let toolbar = Rect::new(area.x, area.y + 1, area.width, 1);
    let page_h = area.height.saturating_sub(3);
    let page = Rect::new(area.x, area.y + 2, area.width, page_h);
    let status = Rect::new(area.x, area.y + 2 + page_h, area.width, 1);

    // Tabs left-to-right, leaving room for the "+" button.
    let mut tabs = Vec::with_capacity(ntabs);
    let mut x = area.x;
    let limit = area.x + area.width.saturating_sub(NEW_TAB_WIDTH);
    for _ in 0..ntabs {
        let remaining = limit.saturating_sub(x);
        let w = TAB_WIDTH.min(remaining);
        if w == 0 {
            break;
        }
        tabs.push(Rect::new(x, tabstrip.y, w, 1));
        x = x.saturating_add(w);
    }
    let new_tab = Rect::new(x.min(limit), tabstrip.y, NEW_TAB_WIDTH, 1);

    // Toolbar buttons at fixed columns, omnibox fills the rest.
    let y = toolbar.y;
    let back = Rect::new(area.x + 1, y, 1, 1);
    let forward = Rect::new(area.x + 3, y, 1, 1);
    let reload = Rect::new(area.x + 5, y, 1, 1);
    let omni_x = area.x + OMNIBOX_X;
    let omni_w = area.width.saturating_sub(OMNIBOX_X + 1);
    let omnibox = Rect::new(omni_x, y, omni_w, 1);

    Regions {
        tabstrip,
        tabs,
        new_tab,
        toolbar,
        back,
        forward,
        reload,
        omnibox,
        page,
        status,
    }
}

/// True if a terminal cell (col,row) falls inside the rect.
pub fn contains(r: Rect, col: u16, row: u16) -> bool {
    col >= r.x && col < r.x + r.width && row >= r.y && row < r.y + r.height
}
