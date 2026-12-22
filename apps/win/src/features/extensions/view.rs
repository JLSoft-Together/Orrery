use crate::ui::chrome::hairline;
use crate::ui::i18n::t_args;
use crate::ui::kit;
use crate::ui::theme::theme;
use crate::ui::tokens::parts::SettingsPage as S;
use crate::ui::tokens::Space;
use crate::vm::channels::{self, Load};
use crate::vm::extensions::{self as ex, ExtError, HooksModel, McpView, Ran, StatusView};
use gpui::{App, Context, Div, FontWeight, IntoElement, Render, SharedString, Window, div, prelude::*};
use serde_json::{Value, json};

pub struct ExtensionsView {
    pub(super) hooks: Load<Result<HooksModel, ExtError>>,
    pub(super) status: Load<Option<StatusView>>,
    pub(super) mcp: Load<Vec<McpView>>,
    pub(super) busy: Option<String>,
    pub(super) ran: Option<(String, Result<Ran, ExtError>)>,
    pub(super) failure: Option<String>,
    pub(super) project: Option<String>,
    seq: u64,
}

pub(super) fn group(title: impl Into<SharedString>, cx: &App) -> Div {
    div().flex().flex_col().gap(Space::XL).min_w_0().child(kit::text(title, S::GROUP_TITLE, kit::Tone::Primary, cx).font_weight(FontWeight::SEMIBOLD))
}

pub(super) fn card(rows: Vec<Div>, cx: &App) -> Div {
    let th = theme(cx);
    let mut c = div().flex().flex_col().min_w_0().px(S::CARD_PAD_X).rounded(S::CARD_RADIUS).border_1().border_color(hairline(th)).bg(th.raised);
    for (i, r) in rows.into_iter().enumerate() {
        let cell = div().flex().items_center().min_h(S::ROW_MIN_H).py(S::ROW_PAD_Y).when(i > 0, |d| d.border_t_1().border_color(th.line));
        c = c.child(cell.child(r.w_full().min_w_0()));
    }
    c
}

impl ExtensionsView {
    pub fn new(cx: &mut Context<Self>) -> ExtensionsView {
        let mut v = ExtensionsView { hooks: Load::Idle, status: Load::Idle, mcp: Load::Idle, busy: None, ran: None, failure: None, project: None, seq: 0 };
        v.reload(cx);
        v
    }

    pub fn set_project(&mut self, project: Option<String>, cx: &mut Context<Self>) {
        if self.project != project {
            self.project = project;
            self.ran = None;
            self.failure = None;
            self.hooks = Load::Loading;
            self.reload_hooks(cx);
        }
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.hooks = Load::Loading;
        self.status = Load::Loading;
        self.mcp = Load::Loading;
        self.reload_hooks(cx);
        channels::request(cx, ex::EXT_STATUS, vec![Value::Null], |this, r, cx| {
            this.status = Load::from_reply(r, ex::parse_status);
            cx.notify();
        });
        channels::request(cx, ex::EXT_MCP, vec![Value::Null, Value::Bool(false)], |this, r, cx| {
            this.mcp = Load::from_reply(r, ex::parse_mcp);
            cx.notify();
        });
        cx.notify();
    }

    pub fn toggle_hook(&mut self, id: &str, on: bool, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(id.to_owned());
        self.failure = None;
        cx.notify();
        channels::request(cx, ex::HOOKS_TOGGLE, ex::toggle_args(id, on, self.project.as_deref()), |this, r, cx| {
            this.busy = None;
            match r.map(|v| ex::parse_toggled(&v)) {
                Ok(Ok(())) => this.reload_hooks(cx),
                Ok(Err(e)) if e.silent() => {}
                Ok(Err(e)) => this.failure = Some(e.key()),
                Err(e) => this.failure = Some(e.key().to_owned()),
            }
            cx.notify();
        });
    }

    fn reload_hooks(&mut self, cx: &mut Context<Self>) {
        self.seq += 1;
        let mine = self.seq;
        channels::request(cx, ex::HOOKS_LIST, vec![json!(self.project)], move |this, r, cx| {
            if this.seq == mine {
                this.hooks = Load::from_reply(r, ex::parse_hooks);
                cx.notify();
            }
        });
    }

    pub fn test_hook(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(id.to_owned());
        self.failure = None;
        self.ran = None;
        cx.notify();
        let owner = id.to_owned();
        channels::request(cx, ex::HOOKS_TEST, ex::test_args(id, self.project.as_deref()), move |this, r, cx| {
            this.busy = None;
            match r.map(|v| ex::parse_ran(&v)) {
                Ok(res) => this.ran = Some((owner, res)),
                Err(e) => this.failure = Some(e.key().to_owned()),
            }
            cx.notify();
        });
    }

    pub fn hooks_model(&self) -> Option<&HooksModel> {
        match &self.hooks {
            Load::Ready(Ok(m)) => Some(m),
            _ => None,
        }
    }

    pub fn hooks_error(&self) -> Option<String> {
        match &self.hooks {
            Load::Ready(Err(e)) => Some(e.key()),
            _ => None,
        }
    }

    pub fn status(&self) -> Option<&StatusView> {
        self.status.ready().and_then(Option::as_ref)
    }

    pub fn mcp(&self) -> &[McpView] {
        match &self.mcp {
            Load::Ready(l) => l,
            _ => &[],
        }
    }

    pub fn ran(&self) -> Option<&(String, Result<Ran, ExtError>)> {
        self.ran.as_ref()
    }

    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    pub fn busy(&self) -> bool {
        self.busy.is_some()
    }
}

impl Render for ExtensionsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut col = div().debug_selector(|| "ext-root".into()).flex().flex_col().gap(S::GROUP_GAP);
        col = col.child(self.hooks_group(cx)).child(self.extensions_group(cx));
        if let Some(key) = self.failure.clone() {
            col = col.child(kit::notice(t_args(cx, &key, &[("detail", String::new())]), cx));
        }
        col
    }
}
