use super::theme::Theme;
use core_vm::sky::{self, Layer, Tile};
use gpui::{App, Bounds, Corners, Global, IntoElement, RenderImage, Styled, canvas, point, px, size};
use image::{Frame, RgbaImage};
use std::collections::HashMap;
use std::sync::Arc;
use ui_base::theme::generated;

#[derive(Default)]
pub struct SkyCache {
    images: HashMap<(&'static str, u32), Arc<RenderImage>>,
}

impl Global for SkyCache {}

impl SkyCache {
    pub fn image(&mut self, layer: &Layer, scale: u32) -> Option<Arc<RenderImage>> {
        let key = (layer.name, scale);
        if let Some(img) = self.images.get(&key) {
            return Some(img.clone());
        }
        let img = Arc::new(render_image(&sky::rasterize(layer, scale))?);
        self.images.insert(key, img.clone());
        Some(img)
    }

    pub fn len(&self) -> usize {
        self.images.len()
    }

    pub fn is_empty(&self) -> bool {
        self.images.is_empty()
    }
}

pub fn render_image(tile: &Tile) -> Option<RenderImage> {
    let mut rgba = tile.rgba.clone();
    for px in rgba.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    let img = RgbaImage::from_raw(tile.width, tile.height, rgba)?;
    Some(RenderImage::new(vec![Frame::new(img)]))
}

pub fn stars_on(theme: &Theme) -> bool {
    theme.is_dark() && generated::theme(theme.id.source().0).is_some_and(|t| t.stars)
}

pub fn layers_for(theme: &Theme) -> &'static [Layer] {
    sky::layers(stars_on(theme), theme.is_dark())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileQuad {
    pub layer: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub fn plan(layers: &[Layer], width: f32, height: f32, scale: u32) -> Vec<TileQuad> {
    let s = scale.max(1);
    let (wpx, hpx) = ((width.max(0.0) * s as f32).ceil() as u32, (height.max(0.0) * s as f32).ceil() as u32);
    let mut out = Vec::new();
    for (i, layer) in layers.iter().enumerate() {
        let (cols, rows) = sky::tile_grid(wpx, hpx, layer, s);
        for r in 0..rows {
            for c in 0..cols {
                out.push(TileQuad { layer: i, x: (c * layer.tile_w) as f32, y: (r * layer.tile_h) as f32, w: layer.tile_w as f32, h: layer.tile_h as f32 });
            }
        }
    }
    out
}

pub fn sky_layer(layers: &'static [Layer]) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            if layers.is_empty() {
                return;
            }
            let scale = window.scale_factor().round().max(1.0) as u32;
            for q in plan(layers, f32::from(bounds.size.width), f32::from(bounds.size.height), scale) {
                let Some(img) = cx.default_global::<SkyCache>().image(&layers[q.layer], scale) else { continue };
                let tile = Bounds { origin: bounds.origin + point(px(q.x), px(q.y)), size: size(px(q.w), px(q.h)) };
                let _ = window.paint_image(tile.intersect(&bounds), tile, Corners::default(), img, 0, false);
            }
        },
    )
    .absolute()
    .inset_0()
}

pub fn cached_images(cx: &App) -> usize {
    cx.try_global::<SkyCache>().map_or(0, SkyCache::len)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::ThemeId;

    #[test]
    fn stars_only_for_galaxy_dark() {
        assert!(stars_on(&Theme::load(ThemeId::Galaxy)));
        assert!(!stars_on(&Theme::load(ThemeId::OrreryLight)));
        assert!(!stars_on(&Theme::load(ThemeId::OrreryDark)));
        assert!(layers_for(&Theme::load(ThemeId::OrreryLight)).is_empty());
        assert_eq!(layers_for(&Theme::load(ThemeId::Galaxy)).len(), 3);
    }

    #[test]
    fn plan_matches_core_quad_count() {
        let layers = layers_for(&Theme::load(ThemeId::Galaxy));
        for (w, h, s) in [(1280.0, 800.0, 1), (1920.0, 1080.0, 2), (333.0, 777.0, 1)] {
            let want = sky::quad_count((w * s as f32).ceil() as u32, (h * s as f32).ceil() as u32, s);
            assert_eq!(plan(layers, w, h, s).len() as u32, want);
        }
        assert!(plan(&[], 800.0, 600.0, 1).is_empty());
    }

    #[test]
    fn plan_tiles_cover_the_area_without_gaps() {
        let layers = layers_for(&Theme::load(ThemeId::Galaxy));
        for q in plan(layers, 700.0, 500.0, 1) {
            assert_eq!(q.x % q.w, 0.0);
            assert_eq!(q.y % q.h, 0.0);
            assert!(q.x < 700.0 && q.y < 500.0);
        }
    }

    #[test]
    fn rasterized_tile_converts_to_bgra_image() {
        let layer = &sky::GALAXY_LAYERS[1];
        let tile = sky::rasterize(layer, 1);
        let img = render_image(&tile).expect("image");
        assert_eq!(img.size(0).width.0 as u32, layer.tile_w);
        assert_eq!(img.size(0).height.0 as u32, layer.tile_h);
        let bytes = img.as_bytes(0).expect("bytes");
        assert_eq!(bytes.len(), tile.rgba.len());
        let lit = tile.rgba.as_chunks::<4>().0.iter().zip(bytes.as_chunks::<4>().0.iter()).find(|(a, _)| a[3] > 0).expect("star pixel");
        assert_eq!((lit.0[0], lit.0[2]), (lit.1[2], lit.1[0]));
    }

    #[test]
    fn cache_rasterizes_once_per_layer_and_scale() {
        let mut cache = SkyCache::default();
        let layer = &sky::GALAXY_LAYERS[1];
        let a = cache.image(layer, 1).unwrap();
        let b = cache.image(layer, 1).unwrap();
        assert!(Arc::ptr_eq(&a, &b));
        cache.image(layer, 2).unwrap();
        assert_eq!(cache.len(), 2);
    }
}
