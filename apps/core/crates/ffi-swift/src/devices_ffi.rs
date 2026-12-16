use core_vm::devices::browser::{self, Device, DEVICES, ZOOM_MAX, ZOOM_MIN};

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BrowserDeviceDto {
    pub id: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct FrameFitDto {
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

fn find(id: &str) -> Option<&'static Device> {
    DEVICES.iter().find(|d| d.id == id)
}

#[uniffi::export]
pub fn devices_browser_list() -> Vec<BrowserDeviceDto> {
    DEVICES.iter().map(|d| BrowserDeviceDto { id: d.id.to_string(), width: d.width, height: d.height }).collect()
}

#[uniffi::export]
pub fn devices_zoom_min() -> u32 {
    ZOOM_MIN
}

#[uniffi::export]
pub fn devices_zoom_max() -> u32 {
    ZOOM_MAX
}

#[uniffi::export]
pub fn devices_step_zoom(zoom: f64, dir: i32) -> u32 {
    browser::step_zoom(zoom, dir)
}

#[uniffi::export]
pub fn devices_frame_fit(id: String, rotated: bool, stage_w: f64, stage_h: f64, gutter: f64) -> Option<FrameFitDto> {
    let fit = browser::frame_fit(find(&id)?, rotated, stage_w, stage_h, gutter)?;
    Some(FrameFitDto { width: fit.width, height: fit.height, scale: fit.scale })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_matches_core() {
        let list = devices_browser_list();
        assert_eq!(list.len(), 5);
        assert_eq!(list[0].id, "responsive");
        assert_eq!((list[1].width, list[1].height), (390, 844));
    }

    #[test]
    fn zoom_and_fit() {
        assert_eq!(devices_step_zoom(100.0, 1), 110);
        assert_eq!(devices_step_zoom(50.0, -1), devices_zoom_min());
        assert_eq!(devices_step_zoom(200.0, 1), devices_zoom_max());
        assert!(devices_frame_fit("responsive".into(), false, 800.0, 600.0, 24.0).is_none());
        assert!(devices_frame_fit("nope".into(), false, 800.0, 600.0, 24.0).is_none());
        let fit = devices_frame_fit("iphone".into(), true, 2000.0, 2000.0, 24.0).unwrap();
        assert_eq!((fit.width, fit.height, fit.scale), (844, 390, 1.0));
    }
}
