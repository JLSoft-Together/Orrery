use super::file_view::{FileKind, kind_of};
use gpui::Image;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub const PASTED_MAX: usize = 50;

#[derive(Clone, Debug, PartialEq)]
pub enum PastedItem {
    Image(Image),
    Files(Vec<String>),
}

#[derive(Clone, Default)]
pub struct PastedImages(Rc<RefCell<Vec<String>>>);

impl PastedImages {
    pub fn list(&self) -> Vec<String> {
        self.0.borrow().clone()
    }

    pub fn add(&self, paths: impl IntoIterator<Item = String>) {
        let mut list = self.0.borrow_mut();
        for p in paths.into_iter().filter(|p| kind_of(p) == FileKind::Image) {
            list.retain(|x| *x != p);
            list.push(p);
        }
        let extra = list.len().saturating_sub(PASTED_MAX);
        list.drain(..extra);
    }

    pub fn forget(&self, gone: impl Fn(&str) -> bool) {
        self.0.borrow_mut().retain(|p| !gone(p));
    }
}

pub fn attach_dir() -> PathBuf {
    std::env::temp_dir().join("orrery-win-attach")
}

pub fn save_image(dir: &Path, img: &Image) -> Option<String> {
    std::fs::create_dir_all(dir).ok()?;
    let ext = format!("{:?}", img.format).to_ascii_lowercase();
    let path = dir.join(format!("paste-{}.{ext}", jiff::Timestamp::now().as_millisecond()));
    std::fs::write(&path, &img.bytes).ok()?;
    Some(path.to_string_lossy().into_owned())
}
