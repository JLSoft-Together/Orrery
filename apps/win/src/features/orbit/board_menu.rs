use super::board_model::{MENU_ECHO_MS, NOTICE_ERR_MS, NOTICE_OK_MS};
use super::board_state::Notice;
use super::view::OrbitView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::vm::machines::SessionRef;
use crate::vm::marks::{SNOOZE_LONG_MIN, SNOOZE_SHORT_MIN};
use gpui::{AnyElement, Context, IntoElement, Pixels, Point, point, SharedString, div, prelude::*};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardItem {
    Open,
    ViewChanges,
    Pin,
    Unpin,
    Snooze15,
    Snooze60,
    Unsnooze,
    Rename,
    Note,
    Subagents,
    CopyName,
    CopyId,
    CopyCwd,
    Reveal,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardFacts {
    pub local: bool,
    pub pinned: bool,
    pub snoozed: bool,
    pub needs: bool,
    pub diff_files: u32,
    pub agents: usize,
    pub has_cwd: bool,
}

impl CardItem {
    pub fn icon(self) -> Icon {
        match self {
            CardItem::Open => Icon::Terminal,
            CardItem::ViewChanges => Icon::Diff,
            CardItem::Pin | CardItem::Unpin => Icon::Pin,
            CardItem::Snooze15 | CardItem::Snooze60 | CardItem::Unsnooze => Icon::Snooze,
            CardItem::Subagents => Icon::Agent,
            CardItem::Rename => Icon::Edit,
            CardItem::Note => Icon::Comment,
            CardItem::CopyName | CardItem::CopyId | CardItem::CopyCwd => Icon::Copy,
            CardItem::Reveal => Icon::Folder,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            CardItem::Open => "orbit.openPane",
            CardItem::ViewChanges => "orbit.viewChanges",
            CardItem::Pin => "orbit.pin",
            CardItem::Unpin => "orbit.unpin",
            CardItem::Snooze15 => "rail.menu.snooze15",
            CardItem::Snooze60 => "rail.menu.snooze60",
            CardItem::Unsnooze => "rail.menu.unsnooze",
            CardItem::Subagents => "card.menu.subagents",
            CardItem::Rename => "rail.menu.rename",
            CardItem::Note => "rail.menu.note",
            CardItem::CopyName => "card.menu.copyName",
            CardItem::CopyId => "card.menu.copyId",
            CardItem::CopyCwd => "rail.menu.copyCwd",
            CardItem::Reveal => "rail.menu.reveal",
        }
    }
}

pub fn clean_path(p: &str) -> String {
    if let Some(rest) = p.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{rest}");
    }
    p.strip_prefix(r"\\?\").unwrap_or(p).to_owned()
}

pub fn card_items(f: &CardFacts) -> Vec<CardItem> {
    let mut v = vec![CardItem::Open];
    if f.local && f.diff_files > 0 {
        v.push(CardItem::ViewChanges);
    }
    v.push(if f.pinned { CardItem::Unpin } else { CardItem::Pin });
    if f.local && f.snoozed {
        v.push(CardItem::Unsnooze);
    } else if f.local && f.needs {
        v.extend([CardItem::Snooze15, CardItem::Snooze60]);
    }
    if f.local {
        v.extend([CardItem::Rename, CardItem::Note]);
    }
    if f.agents > 0 {
        v.push(CardItem::Subagents);
    }
    v.extend([CardItem::CopyName, CardItem::CopyId]);
    if f.has_cwd {
        v.push(CardItem::CopyCwd);
        if f.local {
            v.push(CardItem::Reveal);
        }
    }
    v
}

impl OrbitView {
    pub fn card_facts_of(&self, r: &SessionRef) -> Option<CardFacts> {
        let s = self.session_at(r)?;
        Some(CardFacts {
            local: s.is_local(),
            pinned: s.pinned,
            snoozed: self.data.snoozed.contains(r),
            needs: s.needs_owner(),
            diff_files: s.diff_files,
            agents: s.agents.len(),
            has_cwd: !s.project_path.is_empty(),
        })
    }

    pub fn menu_at(&self) -> Option<Point<Pixels>> {
        self.menu.as_ref().map(|(_, at)| *at)
    }

    pub fn menu_target(&self) -> Option<&SessionRef> {
        self.menu.as_ref().map(|(r, _)| r)
    }

    pub fn notice_text(&self) -> Option<(String, bool)> {
        self.ui.notice.as_ref().map(|n| (n.text.to_string(), n.error))
    }

    pub fn menu_items(&self) -> Vec<CardItem> {
        self.menu.as_ref().and_then(|(r, _)| self.card_facts_of(r)).map(|f| card_items(&f)).unwrap_or_default()
    }

    pub fn open_menu_key(&mut self, r: SessionRef, cx: &mut Context<Self>) {
        if self.session_at(&r).is_none() {
            self.close_menu(cx);
            return;
        }
        self.ui.menu_key_at = Some((Instant::now(), r.clone()));
        let at = self.ui.bounds.borrow().get(&r).map_or(self.ui.mouse, |b| point(b.origin.x, b.origin.y + b.size.height));
        self.open_menu(r, at, cx);
    }

    pub fn open_menu_mouse(&mut self, r: SessionRef, at: Point<Pixels>, cx: &mut Context<Self>) {
        if self.ui.menu_key_at.as_ref().is_some_and(|(t, k)| *k == r && t.elapsed().as_millis() < MENU_ECHO_MS) {
            return;
        }
        self.open_menu(r, at, cx);
    }

    pub fn flash(&mut self, text: SharedString, error: bool, cx: &mut Context<Self>) {
        let seq = self.ui.notice.as_ref().map_or(0, |n| n.seq) + 1;
        self.ui.notice = Some(Notice { text, error, seq });
        let ms = if error { NOTICE_ERR_MS } else { NOTICE_OK_MS };
        self.ui.notice_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(ms)).await;
            let _ = this.update(cx, |v, cx| {
                if v.ui.notice.as_ref().is_some_and(|n| n.seq == seq) {
                    v.ui.notice = None;
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    fn flash_failed(&mut self, cx: &mut Context<Self>) {
        let msg = t(cx, "card.actionFailed");
        self.flash(msg, true, cx);
    }

    pub fn copy_text(&mut self, text: String, cx: &mut Context<Self>) {
        if text.is_empty() {
            let msg = t(cx, "card.copyFailed");
            self.flash(msg, true, cx);
            return;
        }
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        let msg = t(cx, "card.copied");
        self.flash(msg, false, cx);
    }

    pub fn pick_item(&mut self, r: &SessionRef, item: CardItem, cx: &mut Context<Self>) {
        self.menu = None;
        let Some(s) = self.session_at(r).cloned() else {
            cx.notify();
            return;
        };
        match item {
            CardItem::Open => self.open_pane(r, cx),
            CardItem::ViewChanges => self.view_diff(r, cx),
            CardItem::Pin | CardItem::Unpin => self.toggle_pin_of(r, cx),
            CardItem::Snooze15 | CardItem::Snooze60 | CardItem::Unsnooze => {
                let min = match item {
                    CardItem::Snooze15 => Some(SNOOZE_SHORT_MIN),
                    CardItem::Snooze60 => Some(SNOOZE_LONG_MIN),
                    _ => None,
                };
                let id = s.id.clone();
                if !self.vm.update(cx, |m, cx| m.snooze(&id, min, cx)) {
                    self.flash_failed(cx);
                }
            }
            CardItem::Subagents => self.ui.subagents = Some(r.clone()),
            CardItem::Rename => self.start_rename(r.clone(), cx),
            CardItem::Note => self.start_note(r.clone(), cx),
            CardItem::CopyName => self.copy_text(s.title.clone(), cx),
            CardItem::CopyId => self.copy_text(s.id.clone(), cx),
            CardItem::CopyCwd => self.copy_text(s.project_path.clone(), cx),
            CardItem::Reveal => {
                let path = clean_path(&s.project_path);
                if std::path::Path::new(&path).exists() {
                    cx.reveal_path(std::path::Path::new(&path));
                } else {
                    let msg = t(cx, "card.revealFailed");
                    self.flash(msg, true, cx);
                }
            }
        }
        cx.notify();
    }

    pub(super) fn menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (r, at) = self.menu.clone()?;
        let s = self.session_at(&r)?;
        let count = s.agents.len().to_string();
        let mut items = div().flex().flex_col();
        for (i, item) in self.menu_items().into_iter().enumerate() {
            let label = match item {
                CardItem::ViewChanges => t_args(cx, item.key(), &[("count", s.diff_files.to_string())]),
                CardItem::Subagents => t_args(cx, item.key(), &[("count", count.clone())]),
                _ => t(cx, item.key()),
            };
            let r2 = r.clone();
            items = items.child(
                kit::menu_item(("orbit-m", i), false, cx)
                    .child(kit::icon(item.icon(), Tone::Secondary, cx))
                    .child(kit::truncate(label))
                    .on_click(cx.listener(move |this, _, _, cx| this.pick_item(&r2, item, cx))),
            );
        }
        Some(kit::context_menu(at, items, cx))
    }

    pub(super) fn notice_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let n = self.ui.notice.as_ref()?;
        let tone = if n.error { Tone::Status(crate::vm::status::Status::Error) } else { Tone::Secondary };
        let body = kit::notice(n.text.clone(), cx).text_color(tone.color(crate::ui::theme::theme(cx)));
        Some(div().id("board-notice").absolute().bottom(crate::ui::tokens::Space::XL).left_0().right_0().flex().justify_center().child(body).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f() -> CardFacts {
        CardFacts { local: true, needs: true, agents: 2, has_cwd: true, diff_files: 3, ..Default::default() }
    }

    #[test]
    fn local_waiting_card_offers_snooze_diff_reveal() {
        let v = card_items(&f());
        for i in [CardItem::Snooze15, CardItem::Snooze60, CardItem::ViewChanges, CardItem::Reveal, CardItem::Subagents, CardItem::Pin] {
            assert!(v.contains(&i), "{i:?}");
        }
        assert_eq!(v[0], CardItem::Open);
    }

    #[test]
    fn peer_card_has_no_local_only_actions() {
        let v = card_items(&CardFacts { local: false, ..f() });
        for i in [CardItem::Snooze15, CardItem::ViewChanges, CardItem::Reveal, CardItem::Unsnooze] {
            assert!(!v.contains(&i), "{i:?}");
        }
        assert!(v.contains(&CardItem::CopyCwd));
    }

    #[test]
    fn snoozed_pinned_swaps_to_undo_items() {
        let v = card_items(&CardFacts { snoozed: true, pinned: true, ..f() });
        assert!(v.contains(&CardItem::Unsnooze) && v.contains(&CardItem::Unpin));
        assert!(!v.contains(&CardItem::Snooze15) && !v.contains(&CardItem::Pin));
    }

    #[test]
    fn clean_path_drops_verbatim_prefix() {
        assert_eq!(clean_path(r"\\?\C:\work\x"), r"C:\work\x");
        assert_eq!(clean_path(r"\\?\UNC\srv\share"), r"\\srv\share");
        assert_eq!(clean_path("C:/a"), "C:/a");
    }

    #[test]
    fn empty_cwd_and_no_agents_drop_items() {
        let v = card_items(&CardFacts { has_cwd: false, agents: 0, ..f() });
        assert!(!v.contains(&CardItem::CopyCwd) && !v.contains(&CardItem::Subagents));
    }
}
