use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Device {
    pub id: &'static str,
    pub width: u32,
    pub height: u32,
}

pub const DEVICES: [Device; 5] = [
    Device { id: "responsive", width: 0, height: 0 },
    Device { id: "iphone", width: 390, height: 844 },
    Device { id: "ipad", width: 820, height: 1180 },
    Device { id: "laptop", width: 1280, height: 800 },
    Device { id: "desktop", width: 1440, height: 900 },
];

pub const ZOOM_STEPS: [u32; 11] = [50, 67, 75, 80, 90, 100, 110, 125, 150, 175, 200];
pub const ZOOM_MIN: u32 = 50;
pub const ZOOM_MAX: u32 = 200;

pub fn step_zoom(zoom: f64, dir: i32) -> u32 {
    if dir > 0 {
        ZOOM_STEPS.iter().copied().find(|z| f64::from(*z) > zoom).unwrap_or(ZOOM_MAX)
    } else {
        ZOOM_STEPS.iter().rev().copied().find(|z| f64::from(*z) < zoom).unwrap_or(ZOOM_MIN)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FrameFit {
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

pub fn frame_fit(device: &Device, rotated: bool, stage_w: f64, stage_h: f64, gutter: f64) -> Option<FrameFit> {
    if device.id == "responsive" || device.width == 0 {
        return None;
    }
    let (width, height) = if rotated { (device.height, device.width) } else { (device.width, device.height) };
    let fit = |stage: f64, side: u32| ((stage - gutter * 2.0) / f64::from(side)).max(0.05);
    let scale = 1f64.min(fit(stage_w, width)).min(fit(stage_h, height));
    Some(FrameFit { width, height, scale })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_steps_clamp() {
        assert_eq!(step_zoom(100.0, 1), 110);
        assert_eq!(step_zoom(200.0, 1), 200);
        assert_eq!(step_zoom(100.0, -1), 90);
        assert_eq!(step_zoom(50.0, -1), 50);
        assert_eq!(step_zoom(60.0, -1), 50);
    }

    #[test]
    fn frame_fit_never_above_one() {
        assert_eq!(frame_fit(&DEVICES[0], false, 800.0, 600.0, 24.0), None);
        let phone = frame_fit(&DEVICES[1], false, 2000.0, 2000.0, 24.0).unwrap();
        assert_eq!((phone.width, phone.height, phone.scale), (390, 844, 1.0));
        let rot = frame_fit(&DEVICES[1], true, 892.0, 2000.0, 24.0).unwrap();
        assert_eq!((rot.width, rot.height), (844, 390));
        assert!((rot.scale - 1.0).abs() < 1e-12);
        let small = frame_fit(&DEVICES[4], false, 0.0, 0.0, 24.0).unwrap();
        assert_eq!(small.scale, 0.05);
    }
}
