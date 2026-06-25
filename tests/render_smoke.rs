//! Verify the screenshot-to-terminal rendering path without a real browser:
//! synthesize a PNG, decode it, build a half-blocks protocol, and render it
//! into an offscreen ratatui buffer, asserting the page area is actually painted.

use std::io::Cursor;

use image::{ImageFormat, RgbImage};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;
use ratatui_image::picker::Picker;
use ratatui_image::protocol::StatefulProtocol;
use ratatui_image::{Resize, StatefulImage};

use termchrome::render::screenshot;

/// A 200x200 PNG split red (top) / blue (bottom).
fn synthetic_png() -> Vec<u8> {
    let mut img = RgbImage::new(200, 200);
    for (_, y, px) in img.enumerate_pixels_mut() {
        *px = if y < 100 {
            image::Rgb([220, 30, 30])
        } else {
            image::Rgb([30, 60, 220])
        };
    }
    let mut bytes = Vec::new();
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .unwrap();
    bytes
}

#[test]
fn screenshot_paints_into_the_buffer() {
    let png = synthetic_png();
    let img = screenshot::decode_png(&png).expect("decode synthetic png");

    // Deterministic half-blocks picker (no terminal query).
    let picker = Picker::halfblocks();
    let mut proto: StatefulProtocol = screenshot::build_protocol(&picker, img);

    let mut terminal = Terminal::new(TestBackend::new(40, 20)).unwrap();
    terminal
        .draw(|f| {
            let widget = StatefulImage::<StatefulProtocol>::default().resize(Resize::Fit(None));
            f.render_stateful_widget(widget, f.area(), &mut proto);
        })
        .unwrap();

    let buf = terminal.backend().buffer();
    let painted = buf
        .content()
        .iter()
        .any(|c| c.symbol() != " " || c.bg != Color::Reset || c.fg != Color::Reset);
    assert!(painted, "rendered image left the buffer blank");

    // The image is red (top half) and blue (bottom half), so the painted cells
    // must contain more than one distinct color — i.e. real pixels landed, not
    // a single flat fill.
    let mut colors = std::collections::HashSet::new();
    for c in buf.content() {
        if c.bg != Color::Reset {
            colors.insert(c.bg);
        }
        if c.fg != Color::Reset {
            colors.insert(c.fg);
        }
    }
    assert!(
        colors.len() >= 2,
        "expected multiple colors from the image, got {colors:?}"
    );
}
