use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub const DEVICES: &[(&str, u32, u32, u32)] = &[("phone", 1080, 2400, 420), ("compact", 720, 1600, 320), ("tablet", 1600, 2560, 320), ("foldable", 1840, 2208, 420)];
pub const LOCALES: &[&str] = &["", "en", "vi", "fr", "de", "es", "ja", "ko", "ar"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PreviewOptions {
    pub device: usize,
    pub night: bool,
    pub locale: usize,
}

impl PreviewOptions {
    pub fn dims(&self) -> (u32, u32, u32) {
        let (_, w, h, d) = DEVICES[self.device % DEVICES.len()];
        (w, h, d)
    }

    pub fn device_id(&self) -> &'static str {
        DEVICES[self.device % DEVICES.len()].0
    }

    pub fn locale_id(&self) -> &'static str {
        LOCALES[self.locale % LOCALES.len()]
    }

    pub fn next_device(&mut self) {
        self.device = (self.device + 1) % DEVICES.len();
    }

    pub fn next_locale(&mut self) {
        self.locale = (self.locale + 1) % LOCALES.len();
    }

    pub fn toggle_night(&mut self) {
        self.night = !self.night;
    }

    pub fn args(&self, drawable: bool, file: &str) -> Vec<Value> {
        let (w, h, d) = self.dims();
        if drawable {
            vec![json!({ "file": file, "width": w, "height": h, "density": d, "night": self.night })]
        } else {
            let mut req = json!({ "file": file, "device": { "width": w, "height": h, "density": d }, "night": self.night, "scale": 0.5 });
            if !self.locale_id().is_empty() {
                req["locale"] = json!(self.locale_id());
            }
            vec![req]
        }
    }
}

pub fn shot_path(dir: &Path, url: &str) -> PathBuf {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in url.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    dir.join(format!("{h:016x}.png"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_cycle_and_build_request_args() {
        let mut o = PreviewOptions::default();
        assert_eq!((o.dims(), o.device_id(), o.locale_id()), ((1080, 2400, 420), "phone", ""));
        let a = o.args(false, "/p/a.xml");
        assert!(a[0].get("locale").is_none() && a[0]["night"] == json!(false));
        o.next_device();
        o.next_locale();
        o.toggle_night();
        let a = o.args(false, "/p/a.xml");
        assert_eq!((a[0]["device"]["width"].as_u64(), a[0]["locale"].clone(), a[0]["night"].clone()), (Some(720), json!("en"), json!(true)));
        let d = o.args(true, "/p/d.xml");
        assert_eq!((d[0]["density"].as_u64(), d[0].get("locale").is_none(), d[0]["night"].clone()), (Some(320), true, json!(true)));
        for _ in 0..DEVICES.len() {
            o.next_device();
        }
        assert_eq!(o.device, 1);
    }

    #[test]
    fn shot_path_is_stable_per_url_and_unique_across_urls() {
        let dir = Path::new("/t");
        assert_eq!(shot_path(dir, "http://127.0.0.1:1/a?r=1"), shot_path(dir, "http://127.0.0.1:1/a?r=1"));
        assert_ne!(shot_path(dir, "http://127.0.0.1:1/a?r=1"), shot_path(dir, "http://127.0.0.1:1/a?r=2"));
    }
}
