use core_adb::proto::MAX_BODY;
use png::{BitDepth, ColorType, Compression, Encoder};

const FRAME_HEAD: usize = 64;

fn rgba_len(w: i32, h: i32) -> Option<usize> {
    let (w, h) = (usize::try_from(w).ok()?, usize::try_from(h).ok()?);
    w.checked_mul(h)?.checked_mul(4).filter(|n| *n > 0)
}

pub fn fits_in_a_frame(w: i32, h: i32) -> bool {
    rgba_len(w, h).is_some_and(|n| n + FRAME_HEAD <= MAX_BODY as usize)
}

pub fn encode(w: i32, h: i32, rgba: &[u8]) -> Option<Vec<u8>> {
    if rgba_len(w, h) != Some(rgba.len()) {
        return None;
    }
    let mut rgb = Vec::with_capacity(rgba.len() / 4 * 3);
    for p in rgba.as_chunks::<4>().0 {
        rgb.extend_from_slice(&p[..3]);
    }
    let mut out = Vec::with_capacity(rgba.len() / 4);
    let mut e = Encoder::new(&mut out, w as u32, h as u32);
    e.set_color(ColorType::Rgb);
    e.set_depth(BitDepth::Eight);
    e.set_compression(Compression::Fast);
    let mut body = e.write_header().ok()?;
    body.write_image_data(&rgb).ok()?;
    body.finish().ok()?;
    Some(out)
}
