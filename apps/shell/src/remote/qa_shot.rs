use std::io::Cursor;

use base64::Engine;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, ImageReader};

pub const MAX_BYTES: usize = 300 * 1024;
pub const MAX_PIXELS: u64 = 40_000_000;
pub const STEPS: [(u32, u8); 3] = [(1280, 72), (960, 62), (720, 55)];
const PREFIX: &str = "data:image/png;base64,";

#[derive(Debug)]
pub struct Jpeg {
    pub bytes: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

pub fn png_bytes(data_url: &str) -> Option<Vec<u8>> {
    let b64 = data_url.strip_prefix(PREFIX)?;
    base64::engine::general_purpose::STANDARD.decode(b64).ok()
}

pub fn fit(w: u32, h: u32, side: u32) -> (u32, u32) {
    let long = w.max(h);
    if long <= side || long == 0 {
        return (w.max(1), h.max(1));
    }
    let scale = |v: u32| ((u64::from(v) * u64::from(side) + u64::from(long) / 2) / u64::from(long)).max(1) as u32;
    (scale(w), scale(h))
}

pub fn to_jpeg(png: &[u8]) -> Option<Jpeg> {
    let (w0, h0) = ImageReader::with_format(Cursor::new(png), ImageFormat::Png).into_dimensions().ok()?;
    if u64::from(w0) * u64::from(h0) > MAX_PIXELS || w0 == 0 || h0 == 0 {
        return None;
    }
    let img = image::load_from_memory_with_format(png, ImageFormat::Png).ok()?;
    for (side, quality) in STEPS {
        let (w, h) = fit(img.width(), img.height(), side);
        let small = if (w, h) == (img.width(), img.height()) { img.clone() } else { img.resize_exact(w, h, FilterType::Triangle) };
        let rgb = DynamicImage::ImageRgb8(small.to_rgb8());
        let mut bytes = Vec::new();
        JpegEncoder::new_with_quality(&mut bytes, quality).encode_image(&rgb).ok()?;
        if bytes.len() <= MAX_BYTES {
            return Some(Jpeg { bytes, w, h });
        }
    }
    None
}

pub fn encode(j: &Jpeg) -> String {
    base64::engine::general_purpose::STANDARD.encode(&j.bytes)
}
