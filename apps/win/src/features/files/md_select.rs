use super::view::FilesView;
use crate::ui::kit::{self, DiffItem, TextPos};
use crate::ui::tokens::Size;
use gpui::{Context, Pixels, Point, point};

impl FilesView {
    pub(super) fn md_hit(&self, ix: usize, at: Point<Pixels>) -> Option<TextPos> {
        let DiffItem::Row(r) = self.doc.md.as_ref()?.items.get(ix)? else { return None };
        let cells = self.md_layouts.borrow().get(&ix).cloned()?;
        let gap = |b: gpui::Bounds<Pixels>| if at.x < b.left() { f32::from(b.left() - at.x) } else if at.x > b.right() { f32::from(at.x - b.right()) } else { 0.0 };
        let (base, layout) = cells.into_iter().min_by(|a, b| gap(a.1.bounds()).total_cmp(&gap(b.1.bounds())))?;
        let i = match layout.index_for_position(at) {
            Ok(i) | Err(i) => i,
        };
        let col = (base + i).min(r.text.len());
        Some(TextPos { item: ix, col: kit::diff_snap(&r.text, col) })
    }

    pub fn md_point_at(&self, row: usize, col: usize) -> Option<Point<Pixels>> {
        let cells = self.md_layouts.borrow().get(&row).cloned()?;
        let (base, layout) = cells.into_iter().rev().find(|(b, _)| *b <= col)?;
        let at = layout.position_for_index(col - base)?;
        Some(point(at.x + Size::HAIRLINE, at.y + layout.line_height() * 0.5))
    }

    pub(super) fn click_link(&mut self, href: &str, cx: &mut Context<Self>) {
        if self.fsel.has_text() {
            return;
        }
        self.open_link(href, cx);
    }
}
