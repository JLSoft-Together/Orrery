use super::file_view::ext_of;
use gpui::RenderImage;
use image::codecs::{gif::GifDecoder, webp::WebPDecoder};
use image::{AnimationDecoder, DynamicImage, Frame, ImageDecoder, ImageFormat, ImageReader};
use resvg::{tiny_skia, usvg};
use std::io::{Cursor, Read};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock};

pub const IMAGE_MAX_BYTES: u64 = 32 << 20;
pub const IMAGE_MAX_PIXELS: u64 = 24_000_000;
pub const ANIMATION_MAX_PIXELS: u64 = 48_000_000;
pub const ANIMATION_MAX_FRAMES: u64 = 2000;
pub const SVG_MAX_BYTES: u64 = 2 << 20;
pub const SVG_MAX_SIDE: f32 = 2048.0;
const SVG_STACK: usize = 32 << 20;
const SVG_SCALE: f32 = 2.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
    pub still: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageIssue {
    TooBig(u64),
    Pixels(u32, u32, u64),
    Unsupported(u64),
    Unreadable,
}

pub struct Picture {
    pub info: ImageInfo,
    pub image: Arc<RenderImage>,
}

pub fn read_image(path: &str) -> Result<Vec<u8>, ImageIssue> {
    let max = if ext_of(path) == "svg" { SVG_MAX_BYTES } else { IMAGE_MAX_BYTES };
    let file = std::fs::File::open(path).map_err(|_| ImageIssue::Unreadable)?;
    let size = file.metadata().map_err(|_| ImageIssue::Unreadable)?.len();
    if size > max {
        return Err(ImageIssue::TooBig(size));
    }
    let mut bytes = Vec::new();
    file.take(max + 1).read_to_end(&mut bytes).map_err(|_| ImageIssue::Unreadable)?;
    if bytes.len() as u64 > max { Err(ImageIssue::TooBig(bytes.len() as u64)) } else { Ok(bytes) }
}

pub fn decode_image(path: &str, data: &[u8]) -> Result<Picture, ImageIssue> {
    let bytes = data.len() as u64;
    let unsupported = ImageIssue::Unsupported(bytes);
    if ext_of(path) == "svg" {
        let text = std::str::from_utf8(data).map_err(|_| unsupported.clone())?;
        return svg_on_big_stack(text, bytes).ok_or(unsupported);
    }
    let format = image::guess_format(data).map_err(|_| unsupported.clone())?;
    if !matches!(format, ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Gif | ImageFormat::WebP | ImageFormat::Bmp | ImageFormat::Ico) {
        return Err(unsupported);
    }
    let (w, h) = ImageReader::with_format(Cursor::new(data), format).into_dimensions().map_err(|_| unsupported.clone())?;
    let pixels = u64::from(w) * u64::from(h);
    if pixels > IMAGE_MAX_PIXELS {
        return Err(ImageIssue::Pixels(w, h, bytes));
    }
    let (frames, still) = frames_of(data, format, pixels).ok_or(unsupported)?;
    let (width, height) = frames.first().map_or((w, h), |f| f.buffer().dimensions());
    Ok(Picture { info: ImageInfo { width, height, bytes, still }, image: Arc::new(RenderImage::new(frames)) })
}

pub fn thumbnail(path: &str, side: u32) -> Option<Arc<RenderImage>> {
    let full = decode_image(path, &read_image(path).ok()?).ok()?.image;
    let size = full.size(0);
    let first = image::RgbaImage::from_raw(size.width.0 as u32, size.height.0 as u32, full.as_bytes(0)?.to_vec())?;
    let small = if first.width().max(first.height()) > side { DynamicImage::ImageRgba8(first).thumbnail(side, side).into_rgba8() } else { first };
    Some(Arc::new(RenderImage::new(vec![Frame::new(small)])))
}

fn frames_of(data: &[u8], format: ImageFormat, pixels: u64) -> Option<(Vec<Frame>, bool)> {
    match format {
        ImageFormat::Gif => animation(GifDecoder::new(Cursor::new(data)).ok()?, pixels),
        ImageFormat::WebP => {
            let decoder = WebPDecoder::new(Cursor::new(data)).ok()?;
            if decoder.has_animation() { animation(decoder, pixels) } else { single(decoder) }
        }
        _ => single(ImageReader::with_format(Cursor::new(data), format).into_decoder().ok()?),
    }
}

fn single(mut decoder: impl ImageDecoder) -> Option<(Vec<Frame>, bool)> {
    let turn = decoder.orientation().ok()?;
    let mut image = DynamicImage::from_decoder(decoder).ok()?;
    image.apply_orientation(turn);
    let mut frame = Frame::new(image.into_rgba8());
    to_bgra(&mut frame);
    Some((vec![frame], false))
}

fn animation<'a>(decoder: impl AnimationDecoder<'a>, pixels: u64) -> Option<(Vec<Frame>, bool)> {
    let max = usize::try_from((ANIMATION_MAX_PIXELS / pixels.max(1)).clamp(1, ANIMATION_MAX_FRAMES)).unwrap_or(1);
    let mut frames = Vec::new();
    for mut frame in decoder.into_frames().map_while(Result::ok) {
        if frames.len() == max {
            frames.truncate(1);
            return Some((frames, true));
        }
        to_bgra(&mut frame);
        frames.push(frame);
    }
    (!frames.is_empty()).then_some((frames, false))
}

fn to_bgra(frame: &mut Frame) {
    for p in frame.buffer_mut().pixels_mut() {
        p.0.swap(0, 2);
    }
}

static FONTS: LazyLock<Arc<usvg::fontdb::Database>> = LazyLock::new(|| {
    let mut db = usvg::fontdb::Database::new();
    db.load_system_fonts();
    Arc::new(db)
});

fn inner_pixels(data: &[u8]) -> Option<u64> {
    let (w, h) = ImageReader::new(Cursor::new(data)).with_guessed_format().ok()?.into_dimensions().ok()?;
    Some(u64::from(w) * u64::from(h))
}

fn closed_resolver() -> usvg::ImageHrefResolver<'static> {
    let left = AtomicU64::new(IMAGE_MAX_PIXELS);
    let inline = usvg::ImageHrefResolver::default_data_resolver();
    usvg::ImageHrefResolver {
        resolve_data: Box::new(move |mime, data, opt| {
            if data.starts_with(&[0x1f, 0x8b]) {
                return None;
            }
            if let Some(n) = inner_pixels(&data) {
                left.try_update(Ordering::SeqCst, Ordering::SeqCst, |l| l.checked_sub(n)).ok()?;
            }
            inline(mime, data, opt)
        }),
        resolve_string: Box::new(|_, _| None),
    }
}

fn svg_on_big_stack(text: &str, bytes: u64) -> Option<Picture> {
    std::thread::scope(|s| std::thread::Builder::new().name("orrery-svg".into()).stack_size(SVG_STACK).spawn_scoped(s, || draw_svg(text, bytes)).ok()?.join().ok()?)
}

fn draw_svg(text: &str, bytes: u64) -> Option<Picture> {
    let mut options = usvg::Options { image_href_resolver: closed_resolver(), ..Default::default() };
    if text.contains("<text") || text.contains(":text") {
        options.fontdb = FONTS.clone();
    }
    let tree = usvg::Tree::from_str(text, &options).ok()?;
    let (w, h) = (tree.size().width(), tree.size().height());
    let scale = (SVG_MAX_SIDE / w.max(h)).min(SVG_SCALE);
    let side = |v: f32| ((v * scale).round() as u32).clamp(1, SVG_MAX_SIDE as u32);
    let mut map = tiny_skia::Pixmap::new(side(w), side(h))?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut map.as_mut());
    let (pw, ph) = (map.width(), map.height());
    let mut data = Vec::with_capacity(map.data().len());
    for p in map.pixels() {
        let c = p.demultiply();
        data.extend([c.blue(), c.green(), c.red(), c.alpha()]);
    }
    let frame = Frame::new(image::RgbaImage::from_raw(pw, ph, data)?);
    let info = ImageInfo { width: w.ceil() as u32, height: h.ceil() as u32, bytes, still: false };
    Some(Picture { info, image: Arc::new(RenderImage::new(vec![frame])) })
}

#[cfg(test)]
#[path = "image_load_tests.rs"]
mod tests;
