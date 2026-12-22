use super::appdata::{AppDataView, Detail, Stage, close_db, failure};
use crate::vm::channels::{self, num_of, str_of};
use crate::vm::devices_data::{DbRows, DbTable, next_page, parse_rows, parse_tables, valid_sql};
use gpui::{AppContext, Context, UniformListScrollHandle};
use serde_json::{Value, json};

#[derive(Clone, Debug)]
pub struct DbState {
    pub handle: String,
    pub tables: Vec<DbTable>,
    pub wal_frames: u32,
    pub table: Option<String>,
    pub query: bool,
    pub page: usize,
    pub rows: Stage<DbRows>,
    pub reveal: bool,
    pub picked: Option<usize>,
    pub expanded: Option<usize>,
    pub scroll: UniformListScrollHandle,
}

impl PartialEq for DbState {
    fn eq(&self, o: &DbState) -> bool {
        self.handle == o.handle && self.table == o.table && self.page == o.page && self.rows == o.rows
    }
}

impl AppDataView {
    pub fn db(&self) -> Option<&DbState> {
        match self.detail.ready() {
            Some(Detail::Db(d)) => Some(d),
            _ => None,
        }
    }

    pub(super) fn db_mut(&mut self) -> Option<&mut DbState> {
        match self.detail.ready_mut() {
            Some(Detail::Db(d)) => Some(d),
            _ => None,
        }
    }

    pub(super) fn db_handle(&self) -> Option<String> {
        self.db().map(|d| d.handle.clone())
    }

    pub fn open_db(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(pkg) = self.pkg.clone() else { return };
        let turn = self.begin_detail(name, cx);
        let hub = channels::hub(cx);
        let args = [json!(self.serial), json!(pkg), json!(name)];
        let task = cx.background_spawn(async move { hub.call("ccm:appdata-db-open", &args) });
        cx.spawn(async move |this, cx| {
            let reply = task.await;
            let handle = reply.as_ref().ok().and_then(|v| str_of(v, "handle")).map(str::to_owned);
            let kept = this
                .update(cx, |v, cx| {
                    if v.detail_gen != turn {
                        return false;
                    }
                    let kept = match failure(&reply, cx) {
                        Some(e) => {
                            v.detail = Stage::Failed(e);
                            false
                        }
                        None => {
                            let r: Value = reply.clone().unwrap_or_default();
                            v.detail = Stage::Ready(Detail::Db(Box::new(DbState {
                                handle: str_of(&r, "handle").unwrap_or_default().to_owned(),
                                tables: parse_tables(&r),
                                wal_frames: num_of(&r, "walFrames").unwrap_or(0.0) as u32,
                                table: None,
                                query: false,
                                page: 0,
                                rows: Stage::Idle,
                                reveal: false,
                                picked: None,
                                expanded: None,
                                scroll: UniformListScrollHandle::new(),
                            })));
                            true
                        }
                    };
                    cx.notify();
                    kept
                })
                .unwrap_or(false);
            if !kept && let Some(h) = handle {
                cx.update(|cx| close_db(h, cx));
            }
        })
        .detach();
    }

    fn fetch_rows(&mut self, channel: &'static str, args: Vec<Value>, cx: &mut Context<Self>) {
        self.detail_gen += 1;
        let turn = self.detail_gen;
        if let Some(d) = self.db_mut() {
            d.rows = Stage::Loading;
            d.picked = None;
            d.expanded = None;
        }
        channels::request(cx, channel, args, move |this, r, cx| {
            if this.detail_gen != turn {
                return;
            }
            let failed = failure(&r, cx);
            if let Some(d) = this.db_mut() {
                d.rows = match failed {
                    Some(e) => Stage::Failed(e),
                    None => Stage::Ready(parse_rows(&r.unwrap_or_default())),
                };
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn open_table(&mut self, table: &str, page: usize, cx: &mut Context<Self>) {
        let Some(handle) = self.db_handle() else { return };
        if let Some(d) = self.db_mut() {
            d.table = Some(table.to_owned());
            d.page = page;
            d.query = false;
        }
        self.fetch_rows("ccm:appdata-db-rows", vec![json!(handle), json!(table), json!(page)], cx);
    }

    pub fn turn_page(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(d) = self.db().filter(|d| !d.query) else { return };
        let Some(table) = d.table.clone() else { return };
        let Some(total) = d.rows.ready().map(|r| r.total) else { return };
        if let Some(page) = next_page(d.page, delta, total) {
            self.open_table(&table, page, cx);
        }
    }

    pub fn close_table(&mut self, cx: &mut Context<Self>) {
        self.detail_gen += 1;
        if let Some(d) = self.db_mut() {
            d.table = None;
            d.query = false;
            d.page = 0;
            d.rows = Stage::Idle;
            d.picked = None;
        }
        cx.notify();
    }

    pub fn show_query(&mut self, cx: &mut Context<Self>) {
        self.detail_gen += 1;
        if let Some(d) = self.db_mut() {
            d.table = None;
            d.query = true;
            d.rows = Stage::Idle;
            d.picked = None;
        }
        cx.notify();
    }

    pub fn set_sql(&mut self, sql: &str, cx: &mut Context<Self>) {
        self.sql_input.update(cx, |i, cx| i.set_text(sql, cx));
    }

    pub fn run_query(&mut self, cx: &mut Context<Self>) {
        let sql = self.sql_input.read(cx).text().trim().to_owned();
        let Some(handle) = self.db_handle() else { return };
        if !valid_sql(&sql) || self.db().is_some_and(|d| !d.query || d.rows == Stage::Loading) {
            return;
        }
        self.fetch_rows("ccm:appdata-db-query", vec![json!(handle), json!(sql)], cx);
    }

    pub fn reveal_columns(&mut self, cx: &mut Context<Self>) {
        if let Some(d) = self.db_mut() {
            d.reveal = !d.reveal;
        }
        cx.notify();
    }

    pub fn pick_row(&mut self, ix: usize, cx: &mut Context<Self>) {
        if let Some(d) = self.db_mut() {
            d.picked = (d.picked != Some(ix)).then_some(ix);
            d.expanded = None;
        }
        cx.notify();
    }

    pub fn expand_field(&mut self, ix: usize, cx: &mut Context<Self>) {
        if let Some(d) = self.db_mut() {
            d.expanded = (d.expanded != Some(ix)).then_some(ix);
        }
        cx.notify();
    }
}
