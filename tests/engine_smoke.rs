//! End-to-end smoke test of the browser engine: launch real headless Chrome,
//! load a page, screenshot it, and extract links — all without the TUI.
//!
//! Requires a network connection and an installed Chrome/Chromium, so it's
//! `#[ignore]`d by default. Run with:
//!     cargo test --test engine_smoke -- --ignored --nocapture

use std::sync::mpsc;
use std::time::{Duration, Instant};

use termchrome::engine;
use termchrome::engine::protocol::{EngineCommand, EngineEvent};

#[test]
#[ignore = "requires network + installed Chrome"]
fn loads_and_renders_example_com() {
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (evt_tx, evt_rx) = mpsc::channel();
    let handle = std::thread::spawn(move || engine::run(cmd_rx, evt_tx));

    cmd_tx
        .send(EngineCommand::NewTab {
            id: 1,
            url: "https://example.com".to_string(),
            vw: 800,
            vh: 600,
        })
        .unwrap();

    let mut rendered = None;
    let deadline = Instant::now() + Duration::from_secs(45);
    while Instant::now() < deadline {
        match evt_rx.recv_timeout(Duration::from_secs(45)) {
            Ok(EngineEvent::Rendered(pr)) => {
                rendered = Some(pr);
                break;
            }
            Ok(EngineEvent::Error { message, .. }) => panic!("engine error: {message}"),
            Ok(EngineEvent::LoadStarted { .. }) => {}
            Err(_) => break,
        }
    }

    let _ = cmd_tx.send(EngineCommand::Shutdown);
    let _ = handle.join();

    let pr = rendered.expect("no Rendered event arrived");
    assert!(!pr.png.is_empty(), "screenshot was empty");
    assert!(
        pr.png.starts_with(&[0x89, b'P', b'N', b'G']),
        "screenshot is not a PNG"
    );
    assert!(
        pr.title.to_lowercase().contains("example"),
        "unexpected title: {:?}",
        pr.title
    );
    assert!(pr.page_height > 0.0, "page height not reported");
    eprintln!(
        "OK: title={:?}  png={} bytes  links={}  page_height={}",
        pr.title,
        pr.png.len(),
        pr.links.len(),
        pr.page_height
    );
}
