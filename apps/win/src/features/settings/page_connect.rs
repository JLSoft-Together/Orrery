use super::data::card_of;
use super::pages::SettingsPage;
use super::view::{SettingsEvent, SettingsView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::Space;
use crate::vm::connect::{self, Card, CardState};
use gpui::{Context, Div, SharedString, div, prelude::*};

fn card_icon(card: Card) -> Icon {
    match card {
        Card::Phone => Icon::Phone,
        Card::Telegram => Icon::Telegram,
        Card::Devices => Icon::Device,
        Card::GitHub => Icon::Commit,
    }
}

fn card_keys(card: Card) -> (&'static str, &'static str) {
    match card {
        Card::Phone => ("k1.card.phone.title", "k1.card.phone.sub"),
        Card::Telegram => ("k1.card.tele.title", "k1.card.tele.sub"),
        Card::Devices => ("k1.card.dev.title", "k1.card.dev.sub"),
        Card::GitHub => ("k1.card.gh.title", "k1.card.gh.sub"),
    }
}

impl SettingsView {
    pub(super) fn connect_states(&self) -> Vec<CardState> {
        vec![
            connect::phone(self.value("ccm:remote-status")),
            connect::telegram(self.value(crate::vm::setup_telegram::STATE)),
            connect::devices(self.value("ccm:dev-snapshot")),
            connect::github(self.value(crate::vm::setup_github::LIST)),
        ]
    }

    pub(super) fn manage_open(&self) -> bool {
        self.remote.manage || self.flash.as_deref().is_some_and(|f| f.starts_with("remote") && f != "remoteConnect")
    }

    fn card_click(&mut self, card: Card, cx: &mut Context<Self>) {
        match card {
            Card::Phone if connect::phone(self.value("ccm:remote-status")).primary => cx.emit(SettingsEvent::PairPhone),
            Card::Phone => {
                self.remote.manage = !self.remote.manage;
                cx.notify();
            }
            Card::Telegram => self.open_tele_sheet(cx),
            Card::Devices => cx.emit(SettingsEvent::PairDevice),
            Card::GitHub => self.set_page(SettingsPage::Integrations, cx),
        }
    }

    fn connect_row(&self, s: &CardState, cx: &mut Context<Self>) -> Div {
        let (title, sub) = card_keys(s.card);
        let status = t_args(cx, s.key, &[("n", s.arg.clone()), ("name", s.arg.clone())]);
        let kind = if s.primary { ButtonKind::Primary } else { ButtonKind::Secondary };
        let card = s.card;
        let button = kit::button(SharedString::from(format!("k1-card-{}", card.id())), None, t(cx, s.action), kind, true, cx)
            .debug_selector(move || format!("k1-card-{}", card.id()))
            .on_click(cx.listener(move |this, _, _, cx| this.card_click(card, cx)));
        let text = div().flex_1().min_w_0().flex().flex_col().gap(Space::XXS).child(kit::body(t(cx, title), cx)).child(kit::caption(t(cx, sub), cx));
        let mut row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Space::LG)
            .child(kit::icon(card_icon(card), Tone::Secondary, cx))
            .child(text)
            .child(kit::status_label(s.status, status, cx))
            .child(button);
        if card == Card::Phone && !s.primary {
            row = row.child(
                kit::button("k1-card-phone-more", Some(Icon::Plus), t(cx, "k1.card.phone.more"), ButtonKind::Ghost, true, cx)
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(SettingsEvent::PairPhone))),
            );
        }
        row
    }

    pub(super) fn connect_cards(&self, cx: &mut Context<Self>) -> Div {
        let rows: Vec<Div> = self.connect_states().iter().map(|s| self.connect_row(s, cx)).collect();
        self.flash_row("remoteConnect", card_of(rows, cx), cx)
    }

    pub(super) fn manage_head(&self, cx: &mut Context<Self>) -> Div {
        let open = self.manage_open();
        let head = kit::button("k1-manage", Some(if open { Icon::ChevronDown } else { Icon::ChevronRight }), t(cx, "k1.manage.title"), ButtonKind::Ghost, true, cx)
            .debug_selector(|| "k1-manage".into())
            .on_click(cx.listener(|this, _, _, cx| {
                this.remote.manage = !this.remote.manage;
                cx.notify();
            }));
        div().flex().flex_col().gap(Space::XS).child(div().flex().child(head)).when(!open, |d| d.child(kit::caption(t(cx, "k1.manage.hint"), cx)))
    }
}
