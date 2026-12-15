use super::data::{Then, card_of, label_value, state_line, yes_no};
use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::{bool_of, list_of, num_of, str_of};
use gpui::{AnyElement, Context, Div, IntoElement, SharedString, div, prelude::*};
use serde_json::{Value, json};

pub const PICK_AUTO: &str = "auto";

#[derive(Clone, Debug, PartialEq)]
pub struct AccountRow {
    pub id: String,
    pub email: Option<String>,
    pub plan: Option<String>,
    pub logged_in: bool,
}

pub fn account_group(v: &Value, provider: &str) -> (String, Vec<AccountRow>) {
    let g = v.get(provider).cloned().unwrap_or(Value::Null);
    let rows = list_of(&g, "list")
        .iter()
        .filter_map(|r| {
            Some(AccountRow {
                id: str_of(r, "id")?.to_owned(),
                email: str_of(r, "email").map(str::to_owned),
                plan: str_of(r, "plan").map(str::to_owned),
                logged_in: bool_of(r, "loggedIn"),
            })
        })
        .collect();
    (str_of(&g, "pick").unwrap_or("system").to_owned(), rows)
}

impl SettingsView {
    fn account_card(&self, v: &Value, provider: &'static str, cx: &mut Context<Self>) -> Div {
        let (pick, rows) = account_group(v, provider);
        let mut card = kit::card(None, cx).gap(Space::XXS);
        let mut choices: Vec<(String, SharedString, Option<String>)> = vec![(PICK_AUTO.to_owned(), t(cx, "set.accounts.auto"), None)];
        for r in &rows {
            let name = if r.id == "system" { t(cx, "settings.accounts.thisMachine").to_string() } else { r.email.clone().unwrap_or_else(|| r.id.clone()) };
            let sub = [r.email.clone().filter(|_| r.id == "system"), r.plan.clone(), Some(t(cx, if r.logged_in { "set.accounts.in" } else { "set.accounts.out" }).to_string())]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(", ");
            choices.push((r.id.clone(), SharedString::from(name), Some(sub)));
        }
        for (i, (id, name, sub)) in choices.into_iter().enumerate() {
            let on = id == pick;
            card = card.child(
                div()
                    .id(SharedString::from(format!("set-acc-{provider}-{i}")))
                    .flex()
                    .items_center()
                    .gap(Space::MD)
                    .min_h(Size::ROW)
                    .cursor_pointer()
                    .child(kit::radio(on, cx))
                    .child(div().flex_1().min_w_0().flex().flex_col().child(kit::truncate(name)).children(sub.map(|s| kit::caption(SharedString::from(s), cx))))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !on {
                            this.act("ccm:accounts-pick", vec![json!(provider), json!(id.clone())], Then::Refetch("ccm:accounts-list"), cx);
                        }
                    })),
            );
        }
        kit::field_group(t(cx, &format!("settings.accounts.{provider}")), card, cx)
    }

    pub(super) fn accounts_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let load = self.data("ccm:accounts-list").clone();
        let mut col = div().flex().flex_col().gap(Space::XXL).child(kit::caption(t(cx, "settings.accounts.note"), cx));
        if let Some(s) = state_line(&load, cx) {
            return col.child(s).into_any_element();
        }
        let v = load.ready().cloned().unwrap_or(Value::Null);
        col = col.child(self.account_card(&v, "claude", cx)).child(self.account_card(&v, "codex", cx)).child(kit::caption(t(cx, "set.accounts.addLater"), cx));
        col.into_any_element()
    }

    fn github_card(&self, cx: &mut Context<Self>) -> Div {
        let load = self.data("ccm:gh-accounts");
        let col = kit::section(t(cx, "set.int.github"), cx);
        if let Some(s) = state_line(load, cx) {
            return col.child(s);
        }
        let v = load.ready().cloned().unwrap_or(Value::Null);
        let mut rows = Vec::new();
        for a in list_of(&v, "accounts") {
            let login = str_of(a, "login").unwrap_or("?").to_owned();
            let def = bool_of(a, "isDefault");
            rows.push(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::MD)
                    .min_h(Size::ROW)
                    .child(kit::icon(Icon::Account, Tone::Secondary, cx))
                    .child(kit::truncate(SharedString::from(login)).flex_1())
                    .when(def, |d| d.child(kit::tag(t(cx, "set.int.default"), cx))),
            );
        }
        if rows.is_empty() {
            rows.push(kit::caption(t(cx, "set.int.githubEmpty"), cx));
        }
        self.flash_row("github", col.child(card_of(rows, cx)), cx)
    }

    fn deepseek_card(&self, cx: &mut Context<Self>) -> Div {
        let load = self.data("ccm:deepseek-status");
        let col = kit::section(t(cx, "set.int.deepseek"), cx);
        if let Some(s) = state_line(load, cx) {
            return col.child(s);
        }
        let v = load.ready().cloned().unwrap_or(Value::Null);
        let version = str_of(&v, "version").unwrap_or("-").to_owned();
        let logged = v.get("loggedIn").and_then(Value::as_bool);
        let rows = vec![
            kit::setting_row(t(cx, "set.int.installed"), None, yes_no(bool_of(&v, "installed"), cx), cx),
            label_value(t(cx, "set.int.version"), version, cx),
            kit::setting_row(t(cx, "set.int.loggedIn"), None, logged.map_or_else(|| kit::caption(t(cx, "res.na"), cx), |l| yes_no(l, cx)), cx),
        ];
        self.flash_row("deepseek", col.child(card_of(rows, cx)), cx)
    }

    fn capture_card(&self, cx: &mut Context<Self>) -> Div {
        let load = self.data("ccm:capture-get");
        let col = kit::section(t(cx, "set.int.capture"), cx);
        if let Some(s) = state_line(load, cx) {
            return col.child(s);
        }
        let v = load.ready().cloned().unwrap_or(Value::Null);
        let dir = v.get("active").and_then(Value::as_str).or_else(|| v.get("config").and_then(|c| str_of(c, "dir"))).unwrap_or("-").to_owned();
        let mut rows = vec![label_value(t(cx, "set.int.captureDir"), dir, cx)];
        if str_of(&v, "problem").is_some() {
            rows.push(kit::caption(t(cx, "set.int.captureMissing"), cx));
        }
        self.flash_row("capture", col.child(card_of(rows, cx)), cx)
    }

    pub(super) fn integrations_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        div().flex().flex_col().gap(Space::XXL).child(self.github_card(cx)).child(self.deepseek_card(cx)).child(self.capture_card(cx)).into_any_element()
    }

    pub(super) fn data_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let backup = kit::button("settings-backup-export", Some(Icon::Download), t(cx, "set.data.export"), ButtonKind::Secondary, self.busy.is_none(), cx)
            .on_click(cx.listener(|this, _, _, cx| this.act("ccm:backup-export", Vec::new(), Then::Note, cx)));
        let backup = self.flash_row("backup", kit::setting_row(t(cx, "set.data.backup"), Some(t(cx, "set.data.backupHint")), backup, cx), cx);
        let load = self.data("ccm:agentdata-state").clone();
        let mut agent = kit::section(t(cx, "set.data.agent"), cx);
        if let Some(s) = state_line(&load, cx) {
            agent = agent.child(s);
        } else {
            let v = load.ready().cloned().unwrap_or(Value::Null);
            let mut rows = Vec::new();
            for p in list_of(&v, "places") {
                let who = str_of(p, "agent").unwrap_or("?").to_owned();
                let root = str_of(p, "root").unwrap_or("-").to_owned();
                let exists = bool_of(p, "exists");
                rows.push(label_value(SharedString::from(who), if exists { root } else { t_args(cx, "set.data.missing", &[("path", root)]).to_string() }, cx));
            }
            if rows.is_empty() {
                rows.push(kit::caption(t(cx, "set.data.agentEmpty"), cx));
            }
            agent = self.flash_row("agentData", agent.child(card_of(rows, cx)), cx);
        }
        let disk = self.flash_row("disk", kit::notice(t(cx, "set.data.diskOpen"), cx), cx);
        let access = self.flash_row("access", kit::notice(t(cx, "set.data.accessNote"), cx), cx);
        div().flex().flex_col().gap(Space::XXL).child(card_of(vec![backup], cx)).child(agent).child(disk).child(access).into_any_element()
    }

    pub(super) fn update_card(&self, cx: &mut Context<Self>) -> Div {
        let load = self.data("ccm:update-state");
        let col = kit::section(t(cx, "set.about.update"), cx);
        if let Some(s) = state_line(load, cx) {
            return col.child(s);
        }
        let v = load.ready().cloned().unwrap_or(Value::Null);
        let latest = v.get("release").and_then(|r| str_of(r, "version")).map(str::to_owned);
        let phase = str_of(&v, "phase").unwrap_or("idle").to_owned();
        let checked = num_of(&v, "checkedAt").is_some();
        let check = kit::button("settings-update-check", Some(Icon::Refresh), t(cx, "set.about.check"), ButtonKind::Secondary, self.busy.is_none(), cx)
            .on_click(cx.listener(|this, _, _, cx| this.act("ccm:update-check", Vec::new(), Then::Store("ccm:update-state"), cx)));
        let rows = vec![
            label_value(t(cx, "set.about.current"), str_of(&v, "current").unwrap_or("-").to_owned(), cx),
            label_value(t(cx, "set.about.latest"), latest.unwrap_or_else(|| t(cx, if checked { "set.about.upToDate" } else { "set.about.notChecked" }).to_string()), cx),
            label_value(t(cx, "set.about.phase"), phase, cx),
            div().flex().justify_end().child(check),
        ];
        self.flash_row("update", col.child(card_of(rows, cx)), cx)
    }
}
