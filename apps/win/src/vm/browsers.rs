use gpui::{Global, RenderImage};
use std::sync::Arc;

#[derive(Clone)]
pub struct Browser {
    pub id: String,
    pub name: String,
    pub icon: Option<Arc<RenderImage>>,
}

pub trait BrowserHost: Send + Sync {
    fn list(&self) -> Vec<Browser>;
    fn open(&self, id: &str, url: &str) -> bool;
}

#[derive(Clone)]
pub struct BrowserHub(pub Arc<dyn BrowserHost>);

impl Global for BrowserHub {}
