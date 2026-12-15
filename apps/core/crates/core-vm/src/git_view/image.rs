use serde::{Deserialize, Serialize};

use super::changes::ChangeKind;
use crate::js_re::Re;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CompareMode {
    Side,
    Slider,
    Onion,
}

pub const COMPARE_MODES: [CompareMode; 3] = [CompareMode::Side, CompareMode::Slider, CompareMode::Onion];
pub const IMAGE_MODE_KEY: &str = "ccm.imageCompare.mode";

pub fn is_image_path(path: &str) -> bool {
    Re::new(r"\.(?:png|jpe?g|gif|webp|svg|bmp|ico)$", "i").is_match(path)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageSides {
    pub old: Option<String>,
    pub new: bool,
}

pub fn image_sides(kind: ChangeKind, path: &str, orig_path: Option<&str>) -> ImageSides {
    match kind {
        ChangeKind::Added | ChangeKind::Untracked => ImageSides { old: None, new: true },
        ChangeKind::Deleted => ImageSides { old: Some(path.into()), new: false },
        ChangeKind::Renamed => ImageSides { old: Some(orig_path.unwrap_or(path).into()), new: true },
        _ => ImageSides { old: Some(path.into()), new: true },
    }
}

pub fn clamp_percent(n: f64) -> f64 {
    if n.is_finite() {
        n.clamp(0.0, 100.0)
    } else {
        50.0
    }
}

pub fn read_mode(raw: Option<&str>) -> CompareMode {
    match raw {
        Some("slider") => CompareMode::Slider,
        Some("onion") => CompareMode::Onion,
        _ => CompareMode::Side,
    }
}

pub fn write_mode(mode: CompareMode) -> &'static str {
    match mode {
        CompareMode::Side => "side",
        CompareMode::Slider => "slider",
        CompareMode::Onion => "onion",
    }
}

pub const IMAGE_MAX_BYTES: u64 = 20 * 1024 * 1024;
pub const IMAGE_MAX_PIXELS: u64 = 40_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DecodeError {
    TooLarge,
    TooManyPixels,
    Empty,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DecodePlan {
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

pub fn check_bytes(len: u64) -> Result<(), DecodeError> {
    if len == 0 {
        Err(DecodeError::Empty)
    } else if len > IMAGE_MAX_BYTES {
        Err(DecodeError::TooLarge)
    } else {
        Ok(())
    }
}

pub fn decode_plan(src_w: u32, src_h: u32, box_w: u32, box_h: u32, device_scale: f64) -> Result<DecodePlan, DecodeError> {
    if src_w == 0 || src_h == 0 {
        return Err(DecodeError::Empty);
    }
    if u64::from(src_w) * u64::from(src_h) > IMAGE_MAX_PIXELS {
        return Err(DecodeError::TooManyPixels);
    }
    let ds = if device_scale.is_finite() && device_scale > 0.0 { device_scale } else { 1.0 };
    let bw = (f64::from(box_w.max(1)) * ds).max(1.0);
    let bh = (f64::from(box_h.max(1)) * ds).max(1.0);
    let scale = (bw / f64::from(src_w)).min(bh / f64::from(src_h)).min(1.0);
    let w = ((f64::from(src_w) * scale).round() as u32).max(1);
    let h = ((f64::from(src_h) * scale).round() as u32).max(1);
    Ok(DecodePlan { width: w, height: h, scale })
}
