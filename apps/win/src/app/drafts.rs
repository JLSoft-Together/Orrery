use super::root::Root;
use crate::features::files::{DraftList, OpenDraft, startup_args, startup_count};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, delayed};
use crate::vm::channels::request;
use crate::vm::status::Status;
use gpui::{AnyElement, AppContext, Context, IntoElement, Window, div, prelude::*};
use std::time::Duration;

const CHECK_AGAIN: Duration = Duration::from_secs(2);
const CHECK_TRIES: u32 = 60;

impl Root {
    pub fn check_drafts(&mut self, cx: &mut Context<Self>) {
        self.check_drafts_after(0, cx);
    }

    fn check_drafts_after(&mut self, tries: u32, cx: &mut Context<Self>) {
        request(cx, "ccm:draft-list", vec![startup_args(cx)], move |r: &mut Root, reply, cx| match startup_count(&reply, cx) {
            Some(found) => {
                r.drafts_found = found;
                cx.notify();
            }
            None if tries < CHECK_TRIES => delayed(cx, CHECK_AGAIN, move |r, cx| r.check_drafts_after(tries + 1, cx)),
            None => {}
        });
    }

    pub fn drafts_found(&self) -> usize {
        self.drafts_found
    }

    pub fn dismiss_drafts(&mut self, cx: &mut Context<Self>) {
        self.drafts_found = 0;
        cx.notify();
    }

    pub fn open_drafts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_drafts(cx);
        let view = cx.new(DraftList::new);
        let sub = cx.subscribe_in(&view, window, |this, _, ev: &OpenDraft, window, cx| {
            this.close_overlay(window, cx);
            this.open_source(&ev.root, &ev.path, None, window, cx);
        });
        self.open_dialog("drafts", view, window, cx);
        self.attach_dialog_sub(sub);
    }

    pub(super) fn draft_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.drafts_found == 0 {
            return None;
        }
        let close = kit::icon_button("drafts-notice-close", Icon::Close, cx).tooltip(kit::tip(t(cx, "files.draft.dismiss"))).on_click(cx.listener(|this, _, _, cx| this.dismiss_drafts(cx)));
        Some(
            kit::banner(Icon::History, Status::Idle, cx)
                .debug_selector(|| "drafts-notice".into())
                .child(div().flex_1().min_w_0().child(kit::truncate(t_args(cx, "files.draft.notice", &[("count", self.drafts_found.to_string())]))))
                .child(kit::button("drafts-notice-view", None, t(cx, "files.draft.view"), ButtonKind::Secondary, true, cx).debug_selector(|| "drafts-notice-view".into()).on_click(cx.listener(|this, _, window, cx| this.open_drafts(window, cx))))
                .child(close)
                .into_any_element(),
        )
    }
}
