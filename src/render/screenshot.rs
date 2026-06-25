//! Turn PNG screenshot bytes into a `ratatui-image` render protocol.

use std::io::Cursor;

use anyhow::Result;
use image::DynamicImage;
use ratatui_image::picker::Picker;
use ratatui_image::protocol::StatefulProtocol;

/// Decode raw PNG bytes (a viewport screenshot) into an in-memory image.
pub fn decode_png(bytes: &[u8]) -> Result<DynamicImage> {
    let img = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()?
        .decode()?;
    Ok(img)
}

/// Build a resize-able render protocol for the image, using the terminal's
/// detected protocol (half-blocks, or sixel/kitty/iterm2 if available).
pub fn build_protocol(picker: &Picker, img: DynamicImage) -> StatefulProtocol {
    picker.new_resize_protocol(img)
}
