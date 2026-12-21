use super::data::{self, Fetch, Issue, IssueDetail};
use super::render::open_url;
use super::view::GitRemoteView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use gpui::{AnyElement, Context, SharedString, div, prelude::*};

impl GitRemoteView {
    pub(super) fn issues_tab(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(detail) = &self.detail {
            return self.issue_detail(detail, cx);
        }
        match &self.issues {
            Fetch::Failed(e) => self.error_line(&e.code, e.detail.as_deref(), cx),
            Fetch::Ready(list) if list.is_empty() => kit::caption(t(cx, "w8.issues.empty"), cx).p(Space::SM).into_any_element(),
            Fetch::Ready(list) => {
                let rows: Vec<AnyElement> = list.iter().enumerate().map(|(i, it)| self.issue_row(i, it, cx)).collect();
                div().id("w8-issues-list").flex().flex_col().gap(Space::XXS).max_h(Size::PALETTE_LIST).overflow_y_scroll().children(rows).into_any_element()
            }
            _ => kit::caption(t(cx, "w8.loading"), cx).p(Space::SM).into_any_element(),
        }
    }

    fn issue_row(&self, ix: usize, it: &Issue, cx: &mut Context<Self>) -> AnyElement {
        let number = it.number;
        div()
            .id(("w8-issue", ix))
            .flex()
            .items_center()
            .gap(Space::SM)
            .px(Space::SM)
            .py(Space::XS)
            .rounded(crate::ui::shape::radius(crate::ui::shape::Corner::Control, cx))
            .cursor_pointer()
            .hover(|s| s.bg(theme(cx).fill))
            .on_click(cx.listener(move |this, _, _, cx| this.open_issue(number, cx)))
            .child(kit::tag(format!("#{}", it.number), cx))
            .child(kit::body(SharedString::from(it.title.clone()), cx).flex_1().min_w_0().truncate())
            .children(it.labels.iter().take(2).map(|l| kit::tag(SharedString::from(l.clone()), cx)))
            .into_any_element()
    }

    fn issue_detail(&self, detail: &Fetch<IssueDetail>, cx: &mut Context<Self>) -> AnyElement {
        let back = kit::button("w8-issue-back", Some(Icon::ArrowLeft), t(cx, "w8.issues.back"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.back_to_issues(cx)));
        let body: AnyElement = match detail {
            Fetch::Failed(e) => self.error_line(&e.code, e.detail.as_deref(), cx),
            Fetch::Ready(d) => {
                let url = d.url.clone();
                let mut text = data::body_preview(&d.body);
                if d.cut {
                    text.push_str(&format!("\n{}", t(cx, "w8.issues.cut")));
                }
                div()
                    .flex()
                    .flex_col()
                    .gap(Space::SM)
                    .child(div().flex().items_center().gap(Space::SM).child(kit::tag(format!("#{}", d.number), cx)).child(kit::strong(SharedString::from(d.title.clone()), Tone::Primary, cx).flex_1().min_w_0()))
                    .child(div().flex().flex_wrap().gap(Space::XS).children(d.labels.iter().map(|l| kit::tag(SharedString::from(l.clone()), cx))))
                    .child(div().id("w8-issue-body").max_h(Size::PALETTE_LIST).overflow_y_scroll().child(kit::body(SharedString::from(if text.is_empty() { t(cx, "w8.issues.noBody").to_string() } else { text }), cx)))
                    .children(url.map(|u| kit::button("w8-issue-open", Some(Icon::Link), t(cx, "w8.open"), ButtonKind::Secondary, true, cx).on_click(cx.listener(move |_, _, _, cx| open_url(&u, cx)))))
                    .into_any_element()
            }
            _ => kit::caption(t(cx, "w8.loading"), cx).into_any_element(),
        };
        div().flex().flex_col().gap(Space::SM).px(Space::SM).child(div().flex().child(back)).child(body).into_any_element()
    }
}
