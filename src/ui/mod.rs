//! Drawing the Chrome shell: tab strip, toolbar/omnibox, page viewport, status bar.

pub mod layout;

use ratatui::Frame;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Paragraph};
use ratatui_image::protocol::StatefulProtocol;
use ratatui_image::{Resize, StatefulImage};

use crate::app::{App, Mode};
use layout::Regions;

// A muted Chrome-like palette.
const CHROME_BG: Color = Color::Rgb(0x32, 0x33, 0x37);
const TAB_ACTIVE_BG: Color = Color::Rgb(0x1f, 0x20, 0x24);
const TAB_INACTIVE_FG: Color = Color::Rgb(0xb8, 0xbb, 0xbf);
const OMNI_BG: Color = Color::Rgb(0x1f, 0x20, 0x24);
const TEXT: Color = Color::Rgb(0xe8, 0xea, 0xed);
const MUTED: Color = Color::Rgb(0x9a, 0xa0, 0xa6);

pub fn render(f: &mut Frame, app: &mut App) {
    let r = app.regions.clone();
    if r.tabstrip.width == 0 {
        return;
    }
    draw_tabstrip(f, app, &r);
    draw_toolbar(f, app, &r);
    draw_page(f, app, &r);
    draw_status(f, app, &r);
}

fn fill(f: &mut Frame, area: Rect, color: Color) {
    f.render_widget(Block::new().style(Style::new().bg(color)), area);
}

fn draw_tabstrip(f: &mut Frame, app: &App, r: &Regions) {
    fill(f, r.tabstrip, CHROME_BG);
    for (i, rect) in r.tabs.iter().enumerate() {
        let Some(tab) = app.tabs.tabs.get(i) else { break };
        let active = i == app.tabs.active;
        let prefix = if tab.loading { "◌ " } else { "" };
        let inner = rect.width.saturating_sub(1) as usize;
        let label = format!("{prefix}{}", truncate(tab.label(), inner.saturating_sub(prefix.len())));
        let style = if active {
            Style::new().bg(TAB_ACTIVE_BG).fg(TEXT).add_modifier(Modifier::BOLD)
        } else {
            Style::new().bg(CHROME_BG).fg(TAB_INACTIVE_FG)
        };
        f.render_widget(Paragraph::new(format!(" {label}")).style(style), *rect);
    }
    f.render_widget(
        Paragraph::new(" + ").style(Style::new().bg(CHROME_BG).fg(TEXT)),
        r.new_tab,
    );
}

fn draw_toolbar(f: &mut Frame, app: &App, r: &Regions) {
    fill(f, r.toolbar, CHROME_BG);
    let btn = Style::new().bg(CHROME_BG).fg(TEXT);
    f.render_widget(Paragraph::new("◀").style(btn), r.back);
    f.render_widget(Paragraph::new("▶").style(btn), r.forward);
    f.render_widget(Paragraph::new("⟳").style(btn), r.reload);

    let editing = matches!(app.mode, Mode::Omnibox);
    let content = if editing { app.omnibox.as_str() } else { app.tabs.active().url.as_str() };
    let shown = truncate(content, r.omnibox.width.saturating_sub(2) as usize);
    let style = Style::new()
        .bg(OMNI_BG)
        .fg(if editing { TEXT } else { MUTED });
    f.render_widget(Paragraph::new(format!(" {shown}")).style(style), r.omnibox);

    if editing {
        let cursor_col = r.omnibox.x
            + 1
            + (app.omnibox.chars().count() as u16).min(r.omnibox.width.saturating_sub(2));
        f.set_cursor_position(Position::new(cursor_col, r.omnibox.y));
    }
}

fn draw_page(f: &mut Frame, app: &mut App, r: &Regions) {
    let area = r.page;
    if area.width == 0 || area.height == 0 {
        return;
    }
    fill(f, area, Color::Black);
    let tab = &mut app.tabs.tabs[app.tabs.active];

    if let Some(err) = &tab.error {
        let msg = format!("\n  ⚠  This page could not be loaded.\n\n  {err}");
        f.render_widget(Paragraph::new(msg).style(Style::new().fg(MUTED)), area);
        return;
    }

    if let Some(proto) = tab.image.as_mut() {
        let widget = StatefulImage::<StatefulProtocol>::default().resize(Resize::Fit(None));
        f.render_stateful_widget(widget, area, proto);
    } else {
        let msg = if tab.loading { "  Loading…" } else { "  Ready." };
        f.render_widget(Paragraph::new(msg).style(Style::new().fg(MUTED)), area);
    }
}

fn draw_status(f: &mut Frame, app: &App, r: &Regions) {
    fill(f, r.status, CHROME_BG);
    let text = if let Some(href) = &app.hover_url {
        format!(" 🔗 {href}")
    } else if matches!(app.mode, Mode::Omnibox) {
        " Type a URL or search · Enter to go · Esc to cancel".to_string()
    } else {
        format!(" {}", app.status)
    };
    let shown = truncate(&text, r.status.width as usize);
    f.render_widget(Paragraph::new(shown).style(Style::new().bg(CHROME_BG).fg(MUTED)), r.status);
}

/// Truncate to `max` display columns (approximated by char count), adding an
/// ellipsis when clipped.
fn truncate(s: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    let count = s.chars().count();
    if count <= max {
        return s.to_string();
    }
    if max == 1 {
        return "…".to_string();
    }
    let keep = max - 1;
    let mut out: String = s.chars().take(keep).collect();
    out.push('…');
    out
}
