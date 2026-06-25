//! The browser-engine thread: owns a headless Chrome `Browser` and its tabs,
//! processes [`EngineCommand`]s, and streams [`EngineEvent`]s back to the UI.
//!
//! All Chrome/DevTools interaction happens on this single thread, so the
//! (non-`Send`-friendly) `Browser`/`Tab` handles never cross thread boundaries.
//! The UI thread only ever sees plain data (PNG bytes, link rects, strings).

pub mod protocol;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

use anyhow::{Result, anyhow};
use headless_chrome::protocol::cdp::{Emulation, Page};
use headless_chrome::{Browser, Tab};
use serde::Deserialize;

use crate::js;
use crate::model::link::LinkRect;
use protocol::{EngineCommand, EngineEvent, PageRender, TabId};

/// Page metadata returned by [`js::COLLECT`].
#[derive(Deserialize)]
struct PageMeta {
    title: String,
    url: String,
    #[serde(rename = "scrollY")]
    scroll_y: f64,
    #[serde(rename = "pageHeight")]
    page_height: f64,
    #[serde(rename = "viewportH")]
    viewport_h: f64,
    links: Vec<LinkRect>,
}

struct EngineTab {
    tab: Arc<Tab>,
    vw: u32,
    vh: u32,
}

/// Entry point for the engine thread. Blocks until a `Shutdown` command or the
/// command channel closes.
pub fn run(cmd_rx: Receiver<EngineCommand>, evt_tx: Sender<EngineEvent>) {
    let browser = match Browser::default() {
        Ok(b) => b,
        Err(e) => {
            let _ = evt_tx.send(EngineEvent::Error {
                id: 0,
                message: format!("Failed to launch Chrome: {e}"),
            });
            return;
        }
    };

    let mut tabs: HashMap<TabId, EngineTab> = HashMap::new();

    while let Ok(cmd) = cmd_rx.recv() {
        match cmd {
            EngineCommand::Shutdown => break,

            EngineCommand::NewTab { id, url, vw, vh } => match browser.new_tab() {
                Ok(tab) => {
                    tabs.insert(id, EngineTab { tab, vw, vh });
                    let _ = evt_tx.send(EngineEvent::LoadStarted { id, url: url.clone() });
                    navigate_and_render(&tabs[&id], id, &url, &evt_tx);
                }
                Err(e) => emit_err(&evt_tx, id, format!("new tab failed: {e}")),
            },

            EngineCommand::Navigate { id, url } => {
                if let Some(et) = tabs.get(&id) {
                    let _ = evt_tx.send(EngineEvent::LoadStarted { id, url: url.clone() });
                    navigate_and_render(et, id, &url, &evt_tx);
                }
            }

            EngineCommand::Reload { id } => {
                if let Some(et) = tabs.get(&id) {
                    let _ = evt_tx.send(EngineEvent::LoadStarted {
                        id,
                        url: String::new(),
                    });
                    render_result(et, id, &evt_tx, reload_and_capture(et));
                }
            }

            EngineCommand::Back { id } => history_nav(&tabs, id, "history.back();", &evt_tx),
            EngineCommand::Forward { id } => history_nav(&tabs, id, "history.forward();", &evt_tx),

            EngineCommand::SetViewport { id, vw, vh } => {
                if let Some(et) = tabs.get_mut(&id) {
                    et.vw = vw;
                    et.vh = vh;
                }
                if let Some(et) = tabs.get(&id) {
                    render_result(et, id, &evt_tx, render_capture(et));
                }
            }

            EngineCommand::Scroll { id, dy } => {
                if let Some(et) = tabs.get(&id) {
                    render_result(et, id, &evt_tx, scroll_and_capture(et, dy));
                }
            }

            EngineCommand::CloseTab { id } => {
                if let Some(et) = tabs.remove(&id) {
                    let _ = et.tab.close_with_unload();
                }
            }
        }
    }
}

fn navigate_and_render(et: &EngineTab, id: TabId, url: &str, evt_tx: &Sender<EngineEvent>) {
    let result = (|| -> Result<(Vec<u8>, PageMeta)> {
        apply_viewport(&et.tab, et.vw, et.vh)?;
        et.tab.navigate_to(url)?;
        et.tab.wait_until_navigated()?;
        capture(&et.tab)
    })();
    render_result(et, id, evt_tx, result);
}

fn reload_and_capture(et: &EngineTab) -> Result<(Vec<u8>, PageMeta)> {
    apply_viewport(&et.tab, et.vw, et.vh)?;
    et.tab.reload(false, None)?;
    et.tab.wait_until_navigated()?;
    capture(&et.tab)
}

fn scroll_and_capture(et: &EngineTab, dy: f64) -> Result<(Vec<u8>, PageMeta)> {
    et.tab.evaluate(&format!("window.scrollBy(0, {dy});"), false)?;
    capture(&et.tab)
}

fn render_capture(et: &EngineTab) -> Result<(Vec<u8>, PageMeta)> {
    apply_viewport(&et.tab, et.vw, et.vh)?;
    capture(&et.tab)
}

/// History navigation isn't reliably detected by `wait_until_navigated`, so we
/// give the page a moment to settle before capturing.
fn history_nav(tabs: &HashMap<TabId, EngineTab>, id: TabId, script: &str, evt_tx: &Sender<EngineEvent>) {
    if let Some(et) = tabs.get(&id) {
        let result = (|| -> Result<(Vec<u8>, PageMeta)> {
            et.tab.evaluate(script, false)?;
            std::thread::sleep(Duration::from_millis(500));
            capture(&et.tab)
        })();
        render_result(et, id, evt_tx, result);
    }
}

fn render_result(
    _et: &EngineTab,
    id: TabId,
    evt_tx: &Sender<EngineEvent>,
    result: Result<(Vec<u8>, PageMeta)>,
) {
    match result {
        Ok((png, meta)) => {
            let _ = evt_tx.send(EngineEvent::Rendered(PageRender {
                id,
                png,
                links: meta.links,
                title: meta.title,
                url: meta.url,
                scroll_y: meta.scroll_y,
                page_height: meta.page_height,
                viewport_h: meta.viewport_h,
            }));
        }
        Err(e) => emit_err(evt_tx, id, e.to_string()),
    }
}

fn apply_viewport(tab: &Tab, vw: u32, vh: u32) -> Result<()> {
    tab.call_method(Emulation::SetDeviceMetricsOverride {
        width: vw,
        height: vh,
        device_scale_factor: 1.0,
        mobile: false,
        scale: None,
        screen_width: None,
        screen_height: None,
        position_x: None,
        position_y: None,
        dont_set_visible_size: None,
        screen_orientation: None,
        viewport: None,
        display_feature: None,
        device_posture: None,
    })?;
    Ok(())
}

fn capture(tab: &Tab) -> Result<(Vec<u8>, PageMeta)> {
    let png = tab.capture_screenshot(Page::CaptureScreenshotFormatOption::Png, None, None, true)?;
    let obj = tab.evaluate(js::COLLECT, false)?;
    let meta = match obj.value {
        Some(serde_json::Value::String(s)) => serde_json::from_str::<PageMeta>(&s)?,
        _ => return Err(anyhow!("page metadata not returned")),
    };
    Ok((png, meta))
}

fn emit_err(evt_tx: &Sender<EngineEvent>, id: TabId, message: String) {
    let _ = evt_tx.send(EngineEvent::Error { id, message });
}
