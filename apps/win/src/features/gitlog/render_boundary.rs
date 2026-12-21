use super::range::RangeKind;
use super::view::LogView;
use crate::ui::i18n::t;
use crate::ui::kit::log_graph::{Node, PALETTE, graph_cell};
use crate::ui::kit;
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use core_vm::graph::GraphRow;
use gpui::{AnyElement, Context, FontWeight, Hsla, IntoElement, SharedString, div, prelude::*};

impl LogView {
    pub(super) fn boundary_row(&self, kind: RangeKind, graph: GraphRow, (lanes, colors): (usize, [Hsla; PALETTE]), branch: &str, cols: (bool, bool), cx: &mut Context<Self>) -> AnyElement {
        let th = theme(cx);
        let selected = self.range.as_ref().is_some_and(|r| r.kind == kind);
        let inner = if selected { th.fill_strong } else { th.surface };
        let (id, label, node) = match kind {
            RangeKind::Outgoing => ("log-row-outgoing", "log.row.outgoing", Node::Outgoing),
            RangeKind::Incoming => ("log-row-incoming", "log.row.incoming", Node::Incoming),
        };
        let mut row = kit::list_row(id, selected, cx)
            .debug_selector(move || id.to_owned())
            .h(Size::LOG_ROW)
            .gap(Space::SM)
            .child(graph_cell(graph, lanes, colors, node, inner))
            .child(kit::truncate(t(cx, label)).text_color(theme(cx).ink).font_weight(FontWeight::NORMAL));
        if cols.0 {
            row = row.child(kit::truncate(SharedString::from(branch.to_owned())).flex_none().w(Size::LOG_AUTHOR));
        }
        if cols.1 {
            row = row.child(div().flex_none().w(Size::LOG_DATE));
        }
        if self.compact.is_none() {
            row = row.on_click(cx.listener(move |this, _, window, cx| {
                this.select_range(kind, cx);
                window.focus(&this.focus, cx);
            }));
        }
        row.into_any_element()
    }
}
