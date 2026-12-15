use super::session::{RemotePty, TermFeed, TermSession};
use super::view::TerminalView;
use gpui::{App, AsyncApp, Context, Global, WeakEntity};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

pub const COLS: u16 = 80;
pub const ROWS: u16 = 24;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaneOpen {
    Attach(String),
    Shell(Option<String>),
}

pub trait PaneHost: Send + Sync {
    fn owner(&self, pids: &[u32]) -> Option<String>;
    fn open(&self, what: &PaneOpen, cols: u16, rows: u16, feed: TermFeed) -> Result<Box<dyn RemotePty>, String>;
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
                s.answer_queries();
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

impl TerminalView {
    pub fn attach(pids: Vec<u32>, host: Arc<dyn PaneHost>, cx: &mut Context<Self>) -> TerminalView {
        TerminalView::remote(None, pids, host, cx)
    }

    pub fn hub_shell(cwd: Option<String>, host: Arc<dyn PaneHost>, cx: &mut Context<Self>) -> TerminalView {
        TerminalView::remote(Some(cwd), Vec::new(), host, cx)
    }

    fn remote(shell: Option<Option<String>>, pids: Vec<u32>, host: Arc<dyn PaneHost>, cx: &mut Context<Self>) -> TerminalView {
        let (tx, rx) = async_channel::bounded::<()>(1);
        let mut view = TerminalView::blank(cx);
        view.pending = true;
        let feed = TermFeed::new(COLS, ROWS, tx.clone());
        let task = cx.spawn(async move |this, cx| {
            let (bg, what) = (feed.clone(), shell.clone());
            let opened = cx
                .background_executor()
                .spawn(async move {
                    let open = match what {
                        Some(cwd) => PaneOpen::Shell(cwd),
                        None => match host.owner(&pids) {
                            Some(owner) => PaneOpen::Attach(owner),
                            None => return Opened::Unowned,
                        },
                    };
                    match host.open(&open, COLS, ROWS, bg) {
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
                    Opened::Failed(e) => match shell {
                        Some(cwd) => match TermSession::spawn(COLS, ROWS, cwd.map(PathBuf::from), None, tx) {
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
