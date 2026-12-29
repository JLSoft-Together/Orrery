use super::layout::{LocalLaunch, TabId, TabKind};
use super::view::{WorkspaceView, hub_agent};
use crate::term::remote::PaneIdent;
use crate::vm::launch::{LaunchAgent, LaunchRequest};
pub use crate::vm::pane_link_core::PaneLink;
use crate::window::deliver::Door;
use async_channel::Sender;
use core_vm::workspace::{UiLayout, UiPane, WsPane};
use gpui::{Context, Focusable, Window};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

const RETRY: Duration = Duration::from_secs(2);

pub struct PaneBook {
    link: Arc<dyn PaneLink>,
    poke: Sender<()>,
    idents: HashMap<TabId, PaneIdent>,
    reveal: Option<String>,
    tabs: HashMap<String, String>,
}

pub fn shared(kind: &TabKind) -> bool {
    matches!(kind, TabKind::Local(l) if hub_agent(l).is_some() || (l.command.is_none() && !l.review))
}

pub fn launch_of(p: &WsPane) -> LocalLaunch {
    let agent = LaunchAgent::ALL.into_iter().find(|a| a.id() == p.preset).unwrap_or(LaunchAgent::Shell);
    let mut req = LaunchRequest::local(p.cwd.clone(), agent);
    req.resume = p.resume.clone();
    let text = |k: &str| p.launch.as_ref().and_then(|v| v.get(k)).and_then(|v| v.as_str()).map(str::to_owned);
    req.options.model = text("model");
    req.options.permission = text("permission");
    req.options.effort = text("effort");
    LocalLaunch { name: p.tab_name.clone(), ..LocalLaunch::from_request(&req) }
}

fn ident_of(p: &WsPane) -> PaneIdent {
    PaneIdent { key: p.key.clone(), session: p.session.clone(), fork: p.fork, name: p.name.clone(), account: p.account.clone() }
}

impl WorkspaceView {
    pub fn link_panes(&mut self, link: Arc<dyn PaneLink>, window: &mut Window, cx: &mut Context<Self>) {
        let (poke, pokes) = async_channel::bounded(1);
        self.book = Some(PaneBook { link: link.clone(), poke, idents: HashMap::new(), reveal: None, tabs: HashMap::new() });
        self.poke_panes();
        let door = Door::of(window, cx);
        cx.spawn_in(window, async move |this, cx| {
            while pokes.recv().await.is_ok() {
                let Ok(ui) = this.update(cx, |w, cx| w.ui_layout(cx)) else { return };
                let (task_link, sent) = (link.clone(), ui.clone());
                let Some(panes) = cx.background_executor().spawn(async move { task_link.sync(&sent) }).await else {
                    cx.background_executor().timer(RETRY).await;
                    if this.update(cx, |w, _| w.poke_panes()).is_err() {
                        return;
                    }
                    continue;
                };
                let (me, newer) = (this.clone(), pokes.clone());
                let done = door.deliver(cx, move |window, cx| {
                    if newer.is_empty() {
                        let _ = me.update(cx, |w, cx| w.apply_panes(&ui, &panes, window, cx));
                    }
                });
                if done.await.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    pub fn poke_panes(&self) {
        if let Some(b) = &self.book {
            let _ = b.poke.try_send(());
        }
    }

    pub(super) fn pane_ident(&mut self, id: TabId) -> Option<PaneIdent> {
        let kind = self.layout.tab(id).map(|t| t.kind.clone())?;
        let book = self.book.as_mut().filter(|_| shared(&kind))?;
        let link = book.link.clone();
        Some(book.idents.entry(id).or_insert_with(|| PaneIdent { key: link.new_key(), ..PaneIdent::default() }).clone())
    }

    pub fn pane_key(&self, id: TabId) -> Option<&str> {
        self.book.as_ref()?.idents.get(&id).map(|i| i.key.as_str())
    }

    fn tab_of_key(&self, key: &str) -> Option<TabId> {
        self.layout.tab_ids().find(|id| self.pane_key(*id) == Some(key))
    }

    pub fn may_hold_pane(&self, key: &str) -> bool {
        self.book.is_some() && core_vm::workspace::clean::is_agent_session_id(key)
    }

    pub fn focus_pane(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.tab_of_key(key) {
            self.layout.activate(id);
            self.after_change(window, cx);
        } else if let Some(b) = &mut self.book {
            b.reveal = Some(key.to_owned());
            self.poke_panes();
        }
    }

    pub fn ui_layout(&mut self, cx: &gpui::App) -> UiLayout {
        let live: Vec<TabId> = self.layout.tab_ids().collect();
        if let Some(b) = &mut self.book {
            b.idents.retain(|id, _| live.contains(id));
        }
        let mut out = UiLayout::default();
        for id in live {
            let Some(ident) = self.pane_ident(id) else { continue };
            let Some(TabKind::Local(l)) = self.layout.tab(id).map(|t| t.kind.clone()) else { continue };
            if self.layout.active_tab().is_some_and(|t| t.id == id) {
                out.active = Some(ident.key.clone());
            }
            let cwd = self.tab_cwd(&TabKind::Local(l.clone()), cx);
            out.panes.push(UiPane { key: ident.key, preset: l.agent.id().to_owned(), cwd, resume: l.resume, session: ident.session, name: l.name, started: self.terms.contains_key(&id) });
        }
        out
    }

    fn join_moved(&mut self, panes: &[WsPane]) -> bool {
        let Some(book) = &mut self.book else { return false };
        let now: HashMap<String, String> = panes.iter().map(|p| (p.key.clone(), p.tab.clone())).collect();
        let was = std::mem::replace(&mut book.tabs, now);
        let mut any = false;
        for p in panes.iter().filter(|p| was.get(&p.key).is_some_and(|t| *t != p.tab)) {
            let peers: Vec<TabId> = panes.iter().filter(|x| x.tab == p.tab && x.key != p.key).filter_map(|x| self.tab_of_key(&x.key)).collect();
            if let Some(id) = self.tab_of_key(&p.key) {
                any |= self.layout.join(id, &peers);
            }
        }
        any
    }

    pub fn apply_panes(&mut self, sent: &UiLayout, panes: &[WsPane], window: &mut Window, cx: &mut Context<Self>) {
        let was = self.layout.active_tab().map(|t| t.id);
        let held = was.and_then(|id| self.terms.get(&id)).is_some_and(|(t, _)| t.focus_handle(cx).contains_focused(window, cx));
        let mut changed = false;
        for p in sent.panes.iter().filter(|p| !panes.iter().any(|x| x.key == p.key)) {
            if let Some(id) = self.tab_of_key(&p.key) {
                self.remember(id, cx);
                changed |= self.layout.close(id);
            }
        }
        let mut named = false;
        for p in panes {
            let id = match self.tab_of_key(&p.key) {
                Some(id) => {
                    named |= self.layout.set_name(id, p.tab_name.clone());
                    id
                }
                None => {
                    let id = self.layout.launch_behind(launch_of(p));
                    if let Some(b) = &mut self.book {
                        b.idents.insert(id, ident_of(p));
                    }
                    changed = true;
                    id
                }
            };
            if !p.parked && !self.terms.contains_key(&id) {
                if let Some(kind) = self.layout.tab(id).map(|t| t.kind.clone()) {
                    self.term_for(id, &kind, window, cx);
                }
                changed = true;
            }
        }
        changed |= self.join_moved(panes);
        let reveal = self.book.as_mut().and_then(|b| b.reveal.take()).and_then(|k| self.tab_of_key(&k));
        if let Some(id) = reveal {
            self.layout.activate(id);
        }
        let now = self.layout.active_tab().map(|t| t.id);
        if reveal.is_some() || (now != was && (held || was.is_none())) {
            self.after_change(window, cx);
        } else if changed {
            self.settle_quietly(cx);
        } else if named {
            cx.notify();
        }
    }
}
