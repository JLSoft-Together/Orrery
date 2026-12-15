use super::view::DiskView;
use crate::ui::kit;
use crate::ui::tokens::Size;
use crate::vm::disk_fmt::{DiskEntry, DiskGroup, format_size};
use crate::vm::treemap::layout;
use gpui::{Context, Div, SharedString, div, prelude::*, relative};

pub const MAP_W: f32 = 1000.0;
pub const MAP_H: f32 = 400.0;

pub fn group_index(g: DiskGroup) -> usize {
    match g {
        DiskGroup::Dir => 0,
        DiskGroup::Media => 1,
        DiskGroup::Code => 2,
        DiskGroup::Archive => 3,
        DiskGroup::Doc => 4,
        DiskGroup::App => 5,
        DiskGroup::Other => 6,
    }
}

impl DiskView {
    pub(super) fn treemap(&self, items: &[DiskEntry], cx: &mut Context<Self>) -> Div {
        let sizes: Vec<f64> = items.iter().map(|e| e.size).collect();
        let tiles = layout(&sizes, MAP_W, MAP_H);
        let mut root = div().relative().w_full().h(Size::TREEMAP_H * 2.0).flex_none();
        for t in tiles {
            let Some(e) = items.get(t.index) else { continue };
            let (path, dir) = (e.path.clone(), e.dir);
            let label = if t.w > 60.0 && t.h > 18.0 { format!("{} {}", e.name, format_size(Some(e.size))) } else { String::new() };
            let cell = kit::tile(group_index(e.group()), self.selected.contains(&e.path), cx)
                .id(("disk-tile", t.index))
                .cursor_pointer()
                .left(relative(t.x / MAP_W))
                .top(relative(t.y / MAP_H))
                .w(relative(t.w / MAP_W))
                .h(relative(t.h / MAP_H))
                .child(SharedString::from(label))
                .on_click(cx.listener(move |this, ev: &gpui::ClickEvent, _, cx| {
                    if ev.modifiers().platform || ev.modifiers().control || !dir {
                        this.toggle(&path, cx);
                    } else {
                        this.open(&path, cx);
                    }
                }));
            root = root.child(cell);
        }
        root
    }
}
