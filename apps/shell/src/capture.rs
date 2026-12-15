use std::borrow::Cow;

use image::RgbaImage;

pub use host_core::capture::*;

fn write_rgba(img: RgbaImage) -> bool {
    let (width, height) = img.dimensions();
    if width == 0 || height == 0 {
        return false;
    }
    let data = arboard::ImageData { width: width as usize, height: height as usize, bytes: Cow::Owned(img.into_raw()) };
    arboard::Clipboard::new().and_then(|mut c| c.set_image(data)).is_ok()
}

pub fn clipboard_png(png: &[u8]) -> bool {
    image::load_from_memory(png).is_ok_and(|img| write_rgba(img.to_rgba8()))
}
