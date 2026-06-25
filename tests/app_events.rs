//! Drive the `App` event handling with synthetic key/mouse events and assert it
//! emits the right engine commands — no real terminal or browser required.

use std::sync::mpsc::{self, Receiver};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;
use ratatui_image::picker::Picker;

use termchrome::app::{App, Mode};
use termchrome::engine::protocol::EngineCommand;
use termchrome::model::link::LinkRect;

fn new_app() -> (App, Receiver<EngineCommand>) {
    let (tx, rx) = mpsc::channel();
    let app = App::new(tx, Picker::halfblocks(), "https://example.com");
    (app, rx)
}

fn drain(rx: &Receiver<EngineCommand>) -> Vec<EngineCommand> {
    let mut v = Vec::new();
    while let Ok(c) = rx.try_recv() {
        v.push(c);
    }
    v
}

fn key(code: KeyCode, mods: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, mods)
}

#[test]
fn first_layout_creates_the_initial_tab() {
    let (mut app, rx) = new_app();
    app.tick_layout(Rect::new(0, 0, 100, 30));
    let cmds = drain(&rx);
    assert!(
        matches!(&cmds[..], [EngineCommand::NewTab { id: 1, url, .. }] if url == "https://example.com"),
        "expected one NewTab for the home page, got {cmds:?}"
    );
}

#[test]
fn typing_a_url_and_pressing_enter_navigates() {
    let (mut app, rx) = new_app();
    app.tick_layout(Rect::new(0, 0, 100, 30));
    let _ = drain(&rx); // NewTab

    app.handle_key(key(KeyCode::Char('l'), KeyModifiers::CONTROL));
    assert_eq!(app.mode, Mode::Omnibox);

    app.handle_key(key(KeyCode::Char('u'), KeyModifiers::CONTROL)); // clear
    for c in "rust-lang.org".chars() {
        app.handle_key(key(KeyCode::Char(c), KeyModifiers::NONE));
    }
    app.handle_key(key(KeyCode::Enter, KeyModifiers::NONE));

    assert_eq!(app.mode, Mode::Normal);
    let cmds = drain(&rx);
    assert!(
        matches!(&cmds[..], [EngineCommand::Navigate { id: 1, url }] if url == "https://rust-lang.org"),
        "expected Navigate to https://rust-lang.org, got {cmds:?}"
    );
}

#[test]
fn a_search_query_routes_to_google() {
    let (mut app, rx) = new_app();
    app.tick_layout(Rect::new(0, 0, 100, 30));
    let _ = drain(&rx);

    app.handle_key(key(KeyCode::Char('l'), KeyModifiers::CONTROL));
    app.handle_key(key(KeyCode::Char('u'), KeyModifiers::CONTROL));
    for c in "hello world".chars() {
        app.handle_key(key(KeyCode::Char(c), KeyModifiers::NONE));
    }
    app.handle_key(key(KeyCode::Enter, KeyModifiers::NONE));

    let cmds = drain(&rx);
    assert!(
        matches!(&cmds[..], [EngineCommand::Navigate { url, .. }]
            if url == "https://www.google.com/search?q=hello+world"),
        "expected a Google search navigation, got {cmds:?}"
    );
}

#[test]
fn clicking_a_link_navigates_to_its_href() {
    let (mut app, rx) = new_app();
    app.tick_layout(Rect::new(0, 0, 100, 30));
    let _ = drain(&rx);

    // Place a link covering the top-left of the viewport. Picker::halfblocks()
    // reports a 10x20 cell, so the centre of page cell (0,0) is pixel (5,10).
    let page = app.regions.page;
    app.tabs.tabs[app.tabs.active].links = vec![LinkRect {
        href: "https://clicked.example/".to_string(),
        x: 0.0,
        y: 0.0,
        w: 60.0,
        h: 40.0,
    }];

    app.handle_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: page.x,
        row: page.y,
        modifiers: KeyModifiers::NONE,
    });

    let cmds = drain(&rx);
    assert!(
        matches!(&cmds[..], [EngineCommand::Navigate { url, .. }] if url == "https://clicked.example/"),
        "expected Navigate to the clicked link, got {cmds:?}"
    );
}

#[test]
fn ctrl_t_opens_a_tab_and_q_quits() {
    let (mut app, rx) = new_app();
    app.tick_layout(Rect::new(0, 0, 100, 30));
    let _ = drain(&rx);

    app.handle_key(key(KeyCode::Char('t'), KeyModifiers::CONTROL));
    assert_eq!(app.tabs.tabs.len(), 2);
    let cmds = drain(&rx);
    assert!(
        cmds.iter().any(|c| matches!(c, EngineCommand::NewTab { id: 2, .. })),
        "Ctrl+T should create a second engine tab, got {cmds:?}"
    );

    app.handle_key(key(KeyCode::Char('q'), KeyModifiers::NONE));
    assert!(app.should_quit);
}
