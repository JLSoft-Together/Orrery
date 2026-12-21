use super::view::{DiskEvent, DiskMode, DiskTool, DiskView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::Load;
use crate::vm::disk_fmt::{DiskEntry, breadcrumbs, format_size, percent};
use crate::vm::status::Status;
use gpui::{AnyElement, App, Context, Div, IntoElement, Render, SharedString, Window, div, prelude::*};

fn failed(e: &crate::vm::channels::ChannelError, cx: &App) -> Div {
    kit::notice(t_args(cx, e.key(), &[("detail", e.detail())]), cx)
}

impl DiskView {
    fn volumes_row(&self, cx: &mut Context<Self>) -> Div {
        let mut row = div().flex().flex_wrap().gap(Space::MD);
        match &self.volumes {
            Load::Ready(vs) => {
                for (i, v) in vs.iter().enumerate() {
                    let used = (v.total - v.free).max(0.0);
                    let pct = percent(used, v.total);
                    let tone = if pct >= 90.0 { Tone::Status(Status::Error) } else { Tone::Secondary };
                    let mount = v.mount.clone();
                    let name = if v.label.is_empty() { v.mount.clone() } else { format!("{} ({})", v.label, v.mount) };
                    row = row.child(
                        kit::card(None, cx)
                            .id(("disk-vol", i))
                            .w(Size::COL_LG)
                            .gap(Space::XS)
                            .cursor_pointer()
                            .child(div().flex().items_center().gap(Space::SM).child(kit::icon(Icon::Disk, Tone::Secondary, cx)).child(kit::truncate(SharedString::from(name))))
                            .child(kit::progress((pct / 100.0) as f32, tone, cx))
                            .child(kit::caption(t_args(cx, "disk.free", &[("free", format_size(Some(v.free))), ("total", format_size(Some(v.total)))]), cx))
                            .on_click(cx.listener(move |this, _, _, cx| this.open(&mount, cx))),
                    );
                }
            }
            Load::Failed(e) => row = row.child(failed(e, cx)),
            _ => row = row.child(kit::shimmer(1, cx).w(Size::COL_LG)),
        }
        row
    }

    fn crumbs(&self, cx: &mut Context<Self>) -> Div {
        let mut row = div().flex().flex_wrap().items_center().gap(Space::XS);
        row = row.child(kit::icon_button("disk-up", Icon::ChevronUp, cx).tooltip(kit::tip(t(cx, "disk.up"))).on_click(cx.listener(|this, _, _, cx| this.up(cx))));
        for (i, c) in self.path.as_deref().map(breadcrumbs).unwrap_or_default().into_iter().enumerate() {
            if i > 0 {
                row = row.child(kit::crumb_sep(cx));
            }
            let p = c.path.clone();
            row = row.child(
                kit::button(("disk-crumb", i), None, SharedString::from(c.label), ButtonKind::Ghost, true, cx).on_click(cx.listener(move |this, _, _, cx| this.open(&p, cx))),
            );
        }
        row
    }

    fn tools_row(&self, cx: &mut Context<Self>) -> Div {
        let mut row = div().flex().flex_wrap().items_center().gap(Space::SM);
        for tool in DiskTool::ALL {
            row = row.child(kit::button(tool.id(), None, t(cx, tool.key()), ButtonKind::Ghost, true, cx).on_click(cx.listener(move |_, _, _, cx| cx.emit(DiskEvent::Open(tool)))));
        }
        row
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        let mode = self.mode;
        let seg = kit::segmented(cx)
            .child(kit::segment("disk-mode-list", t(cx, "disk.mode.list"), mode == DiskMode::List, cx).on_click(cx.listener(|this, _, _, cx| this.set_mode(DiskMode::List, cx))))
            .child(kit::segment("disk-mode-map", t(cx, "disk.mode.map"), mode == DiskMode::Map, cx).on_click(cx.listener(|this, _, _, cx| this.set_mode(DiskMode::Map, cx))))
            .child(kit::segment("disk-mode-sun", t(cx, "disk.mode.sun"), mode == DiskMode::Sun, cx).on_click(cx.listener(|this, _, _, cx| this.set_mode(DiskMode::Sun, cx))));
        let scanning = self.progress.is_some();
        let scan = if scanning {
            kit::button("disk-scan-cancel", Some(Icon::Stop), t(cx, "disk.scanCancel"), ButtonKind::Secondary, true, cx)
                .on_click(cx.listener(|this, _, _, cx| this.cancel_scan(cx)))
        } else {
            kit::button("disk-scan", Some(Icon::Refresh), t(cx, "disk.scan"), ButtonKind::Secondary, self.path.is_some(), cx).on_click(cx.listener(|this, _, _, cx| this.scan(cx)))
        };
        div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(div().flex_1().min_w_0().child(self.crumbs(cx)))
            .child(div().w(Size::COL_LG).child(self.search.clone()))
            .child(seg)
            .child(scan)
    }

    fn row(&self, i: usize, e: &DiskEntry, parent: f64, cx: &mut Context<Self>) -> AnyElement {
        let (path, path2, dir) = (e.path.clone(), e.path.clone(), e.dir);
        let sel = self.selected.contains(&e.path);
        let frac = (percent(e.size, parent) / 100.0) as f32;
        kit::table_row(("disk-row", i), sel, cx)
            .child(kit::checkbox(("disk-check", i), sel, true, cx).on_click(cx.listener(move |this, _, _, cx| this.toggle(&path, cx))))
            .child(kit::icon(if e.dir { Icon::Folder } else { Icon::File }, Tone::Secondary, cx))
            .child(div().flex_1().min_w_0().child(kit::truncate(SharedString::from(e.name.clone()))))
            .child(div().w(Size::COL_MD).flex().child(kit::bar(frac, Tone::Secondary, cx)))
            .child(kit::cell(Size::COL_SM).child(kit::mono(SharedString::from(format_size(Some(e.size))), Tone::Secondary, cx)))
            .child(
                kit::icon_button(("disk-reveal", i), Icon::Folder, cx)
                    .tooltip(kit::tip(t(cx, "disk.reveal")))
                    .on_click(cx.listener(move |this, _, _, cx| this.reveal(&path2.clone(), cx))),
            )
            .when(dir, |r| {
                let p = e.path.clone();
                r.cursor_pointer().on_click(cx.listener(move |this, ev: &gpui::ClickEvent, _, cx| {
                    if ev.click_count() >= 2 {
                        this.open(&p, cx);
                    }
                }))
            })
            .into_any_element()
    }

    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        if !self.query.is_empty() && self.query.chars().count() >= 2 {
            return match &self.results {
                Load::Ready(r) => {
                    let mut col = div().flex().flex_col().child(kit::caption(t_args(cx, "disk.results", &[("count", format!("{:.0}", r.total))]), cx));
                    for (i, e) in r.items.iter().enumerate() {
                        col = col.child(self.row(i, e, r.items.first().map_or(1.0, |f| f.size.max(1.0)), cx));
                    }
                    col.into_any_element()
                }
                Load::Failed(e) => failed(e, cx).into_any_element(),
                _ => kit::shimmer(4, cx).into_any_element(),
            };
        }
        match &self.children {
            Load::Ready(c) if c.items.is_empty() => kit::empty_state(Icon::Folder, t(cx, "disk.emptyTitle"), t(cx, "disk.emptyBody"), cx).into_any_element(),
            Load::Ready(c) => {
                let items = c.items.clone();
                if self.mode == DiskMode::Sun {
                    return self.sunburst(cx).into_any_element();
                }
                if self.mode == DiskMode::Map {
                    return self.treemap(&items, cx).into_any_element();
                }
                let parent = c.size.max(items.iter().map(|e| e.size).sum::<f64>()).max(1.0);
                let mut col = div().flex().flex_col();
                for (i, e) in items.iter().enumerate() {
                    col = col.child(self.row(i, e, parent, cx));
                }
                col.into_any_element()
            }
            Load::Failed(e) => failed(e, cx).into_any_element(),
            _ => kit::shimmer(6, cx).into_any_element(),
        }
    }

    fn banners(&self, cx: &mut Context<Self>) -> Vec<Div> {
        let mut out = Vec::new();
        if let Some(p) = &self.progress {
            out.push(kit::banner(Icon::Working, Status::Working, cx).child(t_args(
                cx,
                "disk.scanning",
                &[("files", format!("{:.0}", p.files)), ("size", format_size(Some(p.bytes)))],
            )));
        }
        if !self.selected.is_empty() {
            let n = self.selected.len();
            out.push(
                kit::banner(Icon::Trash, Status::Waiting, cx)
                    .child(div().flex_1().child(t_args(cx, "disk.selected", &[("count", n.to_string())])))
                    .child(kit::button("disk-clear", None, t(cx, "disk.clear"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| {
                        this.selected.clear();
                        cx.notify();
                    })))
                    .child(
                        kit::button("disk-trash", Some(Icon::Trash), t(cx, "disk.trash"), ButtonKind::Secondary, !self.busy, cx)
                            .on_click(cx.listener(|this, _, _, cx| this.delete(false, cx))),
                    )
                    .child(
                        kit::button("disk-delete", None, t(cx, "disk.delete"), ButtonKind::Danger, !self.busy, cx).on_click(cx.listener(|this, _, _, cx| this.delete(true, cx))),
                    ),
            );
        }
        if let Some(d) = &self.deleted {
            let key = if d.permanent { "disk.deletedPerm" } else { "disk.deletedTrash" };
            out.push(kit::notice(t_args(cx, key, &[("count", d.done.len().to_string()), ("size", format_size(Some(d.freed))), ("failed", d.failed.len().to_string())]), cx));
        }
        out
    }
}

impl Render for DiskView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let note = match &self.status {
            Load::Ready(s) if !s.indexed => Some(kit::notice(t(cx, "disk.notIndexed"), cx)),
            _ => None,
        };
        let banners = self.banners(cx);
        kit::canvas_fill(cx).debug_selector(|| "page.disk".into()).flex().flex_col().child(kit::page_header(Icon::Disk, t(cx, "disk.title"), cx).debug_selector(|| "page.disk.head".into())).child(
            div()
                .id("disk-body")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .p(Space::X3L)
                .flex()
                .flex_col()
                .gap(Space::XL)
                .child(self.volumes_row(cx))
                .child(self.tools_row(cx))
                .children(note)
                .child(self.toolbar(cx))
                .children(banners)
                .child(self.body(cx))
                .child(kit::caption(t(cx, "disk.safety"), cx)),
        )
    }
}
