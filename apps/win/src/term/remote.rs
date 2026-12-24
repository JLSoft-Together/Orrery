use super::session::{RemotePty, TermFeed, TermSession};
use super::view::TerminalView;
use crate::vm::pane_input::{AnswerOutcome, ItemKey, MenuAnswerOutcome, MenuItem, MenuSeen};
use gpui::{App, AsyncApp, Context, Global, WeakEntity};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use term_core::menu::ScreenAsk;

pub const COLS: u16 = 80;
pub const ROWS: u16 = 24;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaneOpen {
    Attach(String),
    Shell(Option<String>),
    Agent { preset: String, cwd: Option<String>, model: Option<String>, permission: Option<String>, effort: Option<String>, resume: Option<String> },
}

impl PaneOpen {
    pub fn kills_on_close(&self) -> bool {
        !matches!(self, PaneOpen::Attach(_))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaneIdent {
    pub key: String,
    pub session: Option<String>,
    pub fork: bool,
    pub name: Option<String>,
    pub account: Option<String>,
}

pub trait PaneHost: Send + Sync {
    fn owner(&self, pids: &[u32]) -> Option<String>;
    fn open(&self, what: &PaneOpen, cols: u16, rows: u16, feed: TermFeed) -> Result<Box<dyn RemotePty>, String>;
    fn open_as(&self, _ident: &PaneIdent, what: &PaneOpen, cols: u16, rows: u16, feed: TermFeed) -> Result<Box<dyn RemotePty>, String> {
        self.open(what, cols, rows, feed)
    }
    fn send_keys(&self, _owner: &str, _bytes: &[u8]) -> bool {
        false
    }
    fn screen_clear(&self, _owner: &str) -> bool {
        false
    }
    fn screen_ask(&self, _owner: &str) -> Option<ScreenAsk> {
        None
    }
    fn answer_item(&self, _item: &ItemKey, _text: &str) -> AnswerOutcome {
        AnswerOutcome::Unavailable
    }
    fn menu_items(&self, _owner: &str) -> Option<Vec<MenuItem>> {
        None
    }
    fn menu_seen(&self, _owner: &str) -> Option<MenuSeen> {
        None
    }
    fn answer_menu_sig(&self, _pane_key: &str, _sig: &str, _index: i64) -> MenuAnswerOutcome {
        MenuAnswerOutcome::Unavailable
    }
    fn answer_menu(&self, _owner: &str, _item: usize) -> bool {
        false
    }
    fn view(&self, _owner: &str, _wait: std::time::Duration) -> Option<Box<dyn RemotePty>> {
        None
    }
}

#[derive(Clone)]
pub struct PaneHosts(pub Arc<dyn PaneHost>);

impl Global for PaneHosts {}

pub fn pane_host(cx: &App) -> Option<Arc<dyn PaneHost>> {
    cx.try_global::<PaneHosts>().map(|h| h.0.clone())
}

pub(super) async fn pump(rx: async_channel::Receiver<()>, this: WeakEntity<TerminalView>, cx: &mut AsyncApp) {
    while rx.recv().await.is_ok() {
        let alive = this.update(cx, |v, cx| {
            if let Some(s) = &v.session {
                let copied = s.answer_queries();
                v.take_clipboard(copied, cx);
            }
            super::problem_scan::output(cx.entity_id(), &v.session, cx);
            let done = v.session.as_ref().map(|s| s.marks().lock().take_history()).unwrap_or_default();
            if !done.is_empty() {
                cx.emit(super::view::TermEvent::Commands(done));
            }
            cx.notify();
        });
        if alive.is_err() {
            break;
        }
    }
}

enum Opened {
    Remote(Box<dyn RemotePty>),
    Unowned,
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalFallback {
    pub cwd: Option<String>,
    pub command: Option<String>,
}

impl TerminalView {
    pub fn attach(pids: Vec<u32>, host: Arc<dyn PaneHost>, cx: &mut Context<Self>) -> TerminalView {
        TerminalView::remote(None, None, None, pids, host, cx)
    }

    pub fn hub_shell(cwd: Option<String>, host: Arc<dyn PaneHost>, cx: &mut Context<Self>) -> TerminalView {
        let fallback = LocalFallback { cwd: cwd.clone(), command: None };
        TerminalView::hub_pane(PaneOpen::Shell(cwd), Some(fallback), None, host, cx)
    }

    pub fn hub_pane(open: PaneOpen, fallback: Option<LocalFallback>, ident: Option<PaneIdent>, host: Arc<dyn PaneHost>, cx: &mut Context<Self>) -> TerminalView {
        TerminalView::remote(Some(open), fallback, ident, Vec::new(), host, cx)
    }

    fn remote(open: Option<PaneOpen>, fallback: Option<LocalFallback>, ident: Option<PaneIdent>, pids: Vec<u32>, host: Arc<dyn PaneHost>, cx: &mut Context<Self>) -> TerminalView {
        let (tx, rx) = async_channel::bounded::<()>(1);
        let mut view = TerminalView::blank(cx);
        view.pending = true;
        let feed = TermFeed::new(COLS, ROWS, tx.clone());
        let task = cx.spawn(async move |this, cx| {
            let bg = feed.clone();
            let opened = cx
                .background_executor()
                .spawn(async move {
                    let what = match open {
                        Some(what) => what,
                        None => match host.owner(&pids) {
                            Some(owner) => PaneOpen::Attach(owner),
                            None => return Opened::Unowned,
                        },
                    };
                    let opened = match &ident {
                        Some(ident) => host.open_as(ident, &what, COLS, ROWS, bg),
                        None => host.open(&what, COLS, ROWS, bg),
                    };
                    match opened {
                        Ok(r) => Opened::Remote(r),
                        Err(e) => Opened::Failed(e),
                    }
                })
                .await;
            let ok = this.update(cx, |v, cx| {
                v.pending = false;
                match opened {
                    Opened::Remote(r) => v.session = Some(Rc::new(TermSession::remote(&feed, r))),
                    Opened::Unowned => v.unowned = true,
                    Opened::Failed(e) => match fallback {
                        Some(f) => match TermSession::spawn(COLS, ROWS, f.cwd.map(PathBuf::from), f.command.as_deref(), tx) {
                            Ok(s) => v.session = Some(Rc::new(s)),
                            Err(local) => v.failed = Some(format!("{e}; {local}")),
                        },
                        None => v.failed = Some(e),
                    },
                }
                cx.notify();
            });
            if ok.is_ok() {
                pump(rx, this, cx).await;
            }
        });
        view._wake = Some(task);
        view
    }
}
