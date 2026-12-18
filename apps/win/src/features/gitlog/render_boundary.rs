use super::view::LogView;
use crate::ui::i18n::t;
use crate::ui::kit::log_graph::{Node, PALETTE, graph_cell};
use crate::ui::kit;
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use core_vm::graph::GraphRow;
use gpui::{AnyElement, Context, FontWeight, Hsla, IntoElement, SharedString, div, prelude::*};

impl LogView {
    pub(super) fn boundary_row(&self, graph: GraphRow, lanes: usize, colors: [Hsla; PALETTE], branch: &str, cols: (bool, bool), cx: &mut Context<Self>) -> AnyElement {
        let inner = theme(cx).surface;
        let mut row = kit::list_row("log-row-outgoing", false, cx)
            .debug_selector(|| "log-row-outgoing".to_owned())
            .h(Size::LOG_ROW)
            .gap(Space::SM)
            .child(graph_cell(graph, lanes, colors, Node::Outgoing, inner))
            .child(kit::truncate(t(cx, "log.row.outgoing")).text_color(theme(cx).ink).font_weight(FontWeight::NORMAL));
        if cols.0 {
            row = row.child(kit::truncate(SharedString::from(branch.to_owned())).flex_none().w(Size::LOG_AUTHOR));
        }
        if cols.1 {
            row = row.child(div().flex_none().w(Size::LOG_DATE));
        }
        row.into_any_element()
    }
}
