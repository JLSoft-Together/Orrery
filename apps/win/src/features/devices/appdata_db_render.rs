use super::appdata::{AppDataView, Stage};
use super::appdata_db::DbState;
use super::appdata_render::failed_box;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, RowFn, Tone, VirtualList};
use crate::ui::tokens::{Size, Space};
use crate::vm::devices_data::{COLS_SHOWN, Cell, DbRows, FIELDS_SHOWN, hidden, last_page, masked, valid_sql};
use gpui::{AnyElement, App, Context, Div, IntoElement, SharedString, div, prelude::*};
use std::rc::Rc;

fn short(column: &str, cell: &Cell, reveal: bool, blob: &dyn Fn(u64) -> SharedString) -> SharedString {
    if hidden(column, cell, reveal) {
        return masked().into();
    }
    match cell {
        Cell::Blob(n) => blob(*n),
        c => c.short().unwrap_or_default().into(),
    }
}

fn blob_text(n: u64, cx: &App) -> SharedString {
    t_args(cx, "devices.data.blob", &[("count", n.to_string())])
}

fn columns_line(cells: Vec<SharedString>, more: usize) -> Div {
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(Space::MD)
        .children(cells.into_iter().map(kit::truncate))
        .children((more > 0).then(|| div().flex_none().child(SharedString::from(format!("+{more}")))))
}

impl AppDataView {
    pub(super) fn db_area(&self, d: &DbState, cx: &mut Context<Self>) -> AnyElement {
        let mut col = div().flex().flex_col().gap(Space::MD);
        if d.wal_frames > 0 {
            col = col.child(kit::caption(t_args(cx, "devices.data.walFrames", &[("count", d.wal_frames.to_string())]), cx));
        }
        if d.table.is_none() && !d.query {
            return col.child(self.table_list(d, cx)).into_any_element();
        }
        let title: SharedString = d.table.clone().map_or_else(|| t(cx, "devices.data.query"), Into::into);
        let reveal = d.reveal;
        col = col.child(
            div()
                .flex()
                .items_center()
                .gap(Space::MD)
                .child(kit::button("appdata-tables", Some(Icon::ArrowLeft), t(cx, "devices.data.tables"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.close_table(cx))))
                .child(kit::truncate(title))
                .child(kit::caption(t(cx, "devices.data.reveal"), cx).flex_none())
                .child(kit::switch_compact("appdata-reveal", reveal, true, cx).on_click(cx.listener(|this, _, _, cx| this.reveal_columns(cx)))),
        );
        if d.query {
            let runnable = valid_sql(self.sql_input.read(cx).text()) && d.rows != Stage::Loading;
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::MD)
                    .child(div().flex_1().min_w_0().child(kit::field_box(cx).child(div().flex_1().child(self.sql_input.clone()))))
                    .child(kit::button("appdata-run", Some(Icon::Play), t(cx, "devices.data.run"), ButtonKind::Primary, runnable, cx).on_click(cx.listener(|this, _, _, cx| this.run_query(cx)))),
            );
        }
        col = col.child(match &d.rows {
            Stage::Idle => kit::caption(t(cx, "devices.data.queryHint"), cx).into_any_element(),
            Stage::Loading => kit::shimmer(4, cx).into_any_element(),
            Stage::Failed(e) => failed_box(
                "appdata-rows-retry",
                e.clone(),
                |v, cx| {
                    let Some((table, page, query)) = v.db().map(|d| (d.table.clone(), d.page, d.query)) else { return };
                    match table {
                        Some(t) if !query => v.open_table(&t, page, cx),
                        _ => v.run_query(cx),
                    }
                },
                cx,
            )
            .into_any_element(),
            Stage::Ready(r) if r.rows.is_empty() => kit::empty_state(Icon::List, t(cx, "devices.data.noRowsTitle"), t(cx, "devices.data.noRowsBody"), cx).into_any_element(),
            Stage::Ready(r) => self.records(d, r, cx),
        });
        if d.table.is_some() {
            col = col.child(self.pager(d, cx));
        }
        col.into_any_element()
    }

    fn table_list(&self, d: &DbState, cx: &mut Context<Self>) -> Div {
        let head = div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::caption(t(cx, "devices.data.readOnly"), cx).flex_1())
            .child(kit::button("appdata-query", Some(Icon::Search), t(cx, "devices.data.query"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.show_query(cx))));
        let tables = Rc::new(d.tables.clone());
        let labels: Vec<SharedString> = tables.iter().map(|x| x.rows.map_or_else(|| "-".into(), |n| t_args(cx, "devices.data.rows", &[("count", format!("{n:.0}"))]))).collect();
        let shown = tables.clone();
        let row: RowFn = Rc::new(move |ix, _, _, _, cx| {
            let Some(x) = shown.get(ix) else { return div().into_any_element() };
            div()
                .flex()
                .flex_1()
                .items_center()
                .gap(Space::MD)
                .child(kit::icon(Icon::List, Tone::Secondary, cx))
                .child(kit::truncate(SharedString::from(x.name.clone())))
                .child(kit::tag(x.kind.clone(), cx))
                .child(kit::caption(labels.get(ix).cloned().unwrap_or_default(), cx).flex_none())
                .into_any_element()
        });
        let view = cx.entity().downgrade();
        let list = VirtualList::new("appdata-tables", tables.len(), Size::ROW, d.scroll.clone(), row).on_pick(move |ix, _, _, cx| {
            let Some(name) = tables.get(ix).map(|x| x.name.clone()) else { return };
            let _ = view.update(cx, |v, cx| v.open_table(&name, 0, cx));
        });
        div().flex().flex_col().gap(Space::SM).child(head).child(div().h(Size::SHOT_H).child(list))
    }

    fn records(&self, d: &DbState, r: &DbRows, cx: &mut Context<Self>) -> AnyElement {
        let more = r.columns.len().saturating_sub(COLS_SHOWN);
        let head = columns_line(r.columns.iter().take(COLS_SHOWN).map(|c| SharedString::from(c.clone())).collect(), more);
        let (rows, columns, reveal) = (Rc::new(r.rows.clone()), Rc::new(r.columns.clone()), d.reveal);
        let count = rows.len();
        let row: RowFn = Rc::new(move |ix, _, _, _, cx| {
            let Some(cells) = rows.get(ix) else { return div().into_any_element() };
            let shown = cells.iter().zip(columns.iter()).take(COLS_SHOWN).map(|(c, name)| short(name, c, reveal, &|n| blob_text(n, cx))).collect();
            columns_line(shown, more).into_any_element()
        });
        let view = cx.entity().downgrade();
        let selected = Rc::new(d.picked.into_iter().collect());
        let list = VirtualList::new("appdata-records", count, Size::ROW, d.scroll.clone(), row).state(d.picked, selected).on_pick(move |ix, _, _, cx| {
            let _ = view.update(cx, |v, cx| v.pick_row(ix, cx));
        });
        let mut col = div()
            .flex()
            .flex_col()
            .gap(Space::XS)
            .child(kit::table_head(cx).child(head))
            .child(div().h(Size::SHOT_H).child(list));
        if r.truncated {
            col = col.child(kit::caption(t(cx, "devices.data.truncated"), cx));
        }
        if let Some((ix, cells)) = d.picked.and_then(|i| r.rows.get(i).map(|c| (i, c))) {
            col = col.child(self.record(d, ix, &r.columns, cells, cx));
        }
        col.into_any_element()
    }

    fn record(&self, d: &DbState, ix: usize, columns: &[String], cells: &[Cell], cx: &mut Context<Self>) -> Div {
        let number = d.page * crate::vm::devices_data::DB_PAGE + ix + 1;
        let mut card = kit::card(None, cx).flex().flex_col().gap(Space::XXS).p(Space::SM).child(kit::caption(t_args(cx, "devices.data.rowLabel", &[("row", number.to_string())]), cx));
        for (i, (name, cell)) in columns.iter().zip(cells).enumerate().take(FIELDS_SHOWN) {
            let open = d.expanded == Some(i);
            let value: SharedString = match cell {
                _ if hidden(name, cell, d.reveal) => masked().into(),
                Cell::Text(s) if open => s.clone().into(),
                c => short(name, c, d.reveal, &|n| blob_text(n, cx)),
            };
            let value = if open { div().flex_1().min_w_0().child(value) } else { kit::truncate(value) };
            card = card.child(
                div()
                    .id(("appdata-field", i))
                    .flex()
                    .items_start()
                    .gap(Space::MD)
                    .cursor_pointer()
                    .child(div().w(Size::COL_MD).flex_none().min_w_0().flex().child(kit::truncate(SharedString::from(name.clone()))))
                    .child(value)
                    .on_click(cx.listener(move |this, _, _, cx| this.expand_field(i, cx))),
            );
        }
        card
    }

    fn pager(&self, d: &DbState, cx: &mut Context<Self>) -> Div {
        let ready = d.rows.ready();
        let total = ready.and_then(|r| r.total);
        let last = last_page(total);
        let prev = ready.is_some() && d.page > 0;
        let next = ready.is_some() && last.is_some_and(|l| d.page < l);
        div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::button("appdata-prev", None, t(cx, "devices.data.prev"), ButtonKind::Ghost, prev, cx).on_click(cx.listener(|this, _, _, cx| this.turn_page(-1, cx))))
            .child(kit::caption(t_args(cx, "devices.data.page", &[("page", (d.page + 1).to_string()), ("pages", (last.unwrap_or(d.page) + 1).to_string())]), cx))
            .child(kit::button("appdata-next", None, t(cx, "devices.data.next"), ButtonKind::Ghost, next, cx).on_click(cx.listener(|this, _, _, cx| this.turn_page(1, cx))))
            .children(total.map(|n| kit::caption(t_args(cx, "devices.data.rows", &[("count", format!("{n:.0}"))]), cx)))
    }
}
