use super::map::group_index;
use super::view::DiskView;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{self, SunWedge};
use crate::vm::channels::{self, Load};
use crate::vm::disk_dto as dd;
use crate::vm::disk_fmt::{DiskEntry, format_size};
use crate::vm::sunburst::{child_ring, root_ring};
use gpui::{Context, Div, SharedString, div, prelude::*};
use std::collections::HashMap;

pub const SIDE: f32 = 440.0;
pub const KIDS_TOP: usize = 6;
pub const KIDS_LIMIT: u32 = 24;
pub const ROOT_MAX: usize = 60;
pub const LEGEND_MAX: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct SunItem {
    pub path: String,
    pub name: String,
    pub size: f64,
    pub dir: bool,
}

pub fn build(items: &[DiskEntry], kids: &HashMap<String, Vec<DiskEntry>>, selected: &dyn Fn(&str) -> bool) -> (Vec<SunWedge>, Vec<SunItem>) {
    let top: Vec<&DiskEntry> = items.iter().take(ROOT_MAX).collect();
    let sizes: Vec<f64> = top.iter().map(|e| e.size).collect();
    let mut wedges = Vec::new();
    let mut meta = Vec::new();
    for (i, w) in root_ring(&sizes) {
        let e = top[i];
        wedges.push(SunWedge { wedge: w, group: group_index(e.group()), selected: selected(&e.path) });
        meta.push(SunItem { path: e.path.clone(), name: e.name.clone(), size: e.size, dir: e.dir });
        let Some(list) = e.dir.then(|| kids.get(&e.path)).flatten() else { continue };
        let ksizes: Vec<f64> = list.iter().map(|k| k.size).collect();
        for (j, kw) in child_ring(&w, e.size, &ksizes) {
            let k = &list[j];
            wedges.push(SunWedge { wedge: kw, group: group_index(k.group()), selected: selected(&k.path) });
            meta.push(SunItem { path: k.path.clone(), name: k.name.clone(), size: k.size, dir: k.dir });
        }
    }
    (wedges, meta)
}

impl DiskView {
    pub(super) fn load_sun_kids(&mut self, cx: &mut Context<Self>) {
        let Some(c) = self.children.ready() else { return };
        let dirs: Vec<String> = c.items.iter().filter(|e| e.dir).take(KIDS_TOP).map(|e| e.path.clone()).filter(|p| !self.sun_kids.contains_key(p) && !self.sun_loading.contains(p)).collect();
        for p in dirs {
            self.sun_loading.insert(p.clone());
            let args = dd::children_args(&p, "size", KIDS_LIMIT);
            let key = p.clone();
            let from = self.path.clone();
            channels::request(cx, "ccm:diskmap-children", args.as_array().cloned().unwrap_or_default(), move |this, r, cx| {
                if this.path != from {
                    return;
                }
                this.sun_loading.remove(&key);
                if let Ok(v) = r
                    && let Some(ch) = dd::parse_children(&v)
                {
                    this.sun_kids.insert(key, ch.items);
                    cx.notify();
                }
            });
        }
    }

    fn sun_layout(&self) -> (Vec<SunWedge>, Vec<SunItem>) {
        let Load::Ready(c) = &self.children else { return (Vec::new(), Vec::new()) };
        build(&c.items, &self.sun_kids, &|p| self.selected.contains(p))
    }

    pub(super) fn sun_pick(&mut self, index: usize, additive: bool, cx: &mut Context<Self>) {
        let (_, meta) = self.sun_layout();
        let Some(item) = meta.get(index).cloned() else { return };
        if additive || !item.dir {
            self.toggle(&item.path, cx);
        } else {
            self.open(&item.path, cx);
        }
    }

    pub(super) fn sun_hover_at(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        if self.sun_hover != index {
            self.sun_hover = index;
            cx.notify();
        }
    }

    pub(super) fn sunburst(&self, cx: &mut Context<Self>) -> Div {
        let (wedges, meta) = self.sun_layout();
        let view = cx.entity();
        let hover_view = view.clone();
        let chart = kit::Sunburst::new("disk-sun", wedges, 2, SIDE)
            .on_pick(move |i, additive, _, app| view.update(app, |this, cx| this.sun_pick(i, additive, cx)))
            .on_hover(move |i, _, app| hover_view.update(app, |this, cx| this.sun_hover_at(i, cx)));
        let caption = match self.sun_hover.and_then(|i| meta.get(i)) {
            Some(m) => SharedString::from(format!("{} {}", m.name, format_size(Some(m.size)))),
            None => t(cx, "disk.sun.hint"),
        };
        let mut legend = div().flex().flex_col().gap(crate::ui::tokens::Space::XS).min_w_0().flex_1();
        for e in self.children.ready().map(|c| c.items.as_slice()).unwrap_or_default().iter().take(LEGEND_MAX) {
            legend = legend.child(kit::truncate(SharedString::from(format!("{} {}", e.name, format_size(Some(e.size))))));
        }
        div()
            .flex()
            .gap(crate::ui::tokens::Space::X3L)
            .items_start()
            .child(div().flex().flex_col().gap(crate::ui::tokens::Space::MD).child(chart).child(kit::caption(caption, cx)))
            .child(legend)
            .child(kit::caption(t_args(cx, "disk.sun.rings", &[("count", self.sun_kids.len().to_string())]), cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, size: f64, dir: bool) -> DiskEntry {
        DiskEntry { path: format!("/r/{name}"), name: name.into(), size, dir, mtime: 0.0, cloud: false, kind: None }
    }

    #[test]
    fn inner_ring_follows_children_and_outer_ring_nests_loaded_folders() {
        let items = vec![entry("a", 60.0, true), entry("b", 40.0, false)];
        let mut kids = HashMap::new();
        kids.insert("/r/a".to_owned(), vec![entry("x", 30.0, false), entry("y", 20.0, false)]);
        let (w, m) = build(&items, &kids, &|p| p == "/r/b");
        assert_eq!(w.len(), 4);
        assert_eq!(m.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["a", "x", "y", "b"]);
        assert_eq!((w[0].wedge.ring, w[1].wedge.ring, w[3].wedge.ring), (0, 1, 0));
        assert!(w[1].wedge.a0 >= w[0].wedge.a0 && w[2].wedge.a1 <= w[0].wedge.a1);
        assert!(w[3].selected && !w[0].selected);
        let (none, _) = build(&[], &kids, &|_| false);
        assert!(none.is_empty());
    }
}
