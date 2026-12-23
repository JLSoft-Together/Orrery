use crate::ui::chrome::hairline;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit;
use crate::ui::theme::theme;
use crate::ui::tokens::parts::SettingsPage as S;
use crate::ui::tokens::Space;
use crate::vm::channels::{self, Load};
use crate::vm::extensions::{self as ex, ExtError, HooksModel, McpView, Ran, StatusView};
use gpui::{App, Context, Div, FontWeight, IntoElement, Render, SharedString, Window, div, prelude::*};
use serde_json::Value;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Section {
    #[default]
    All,
    Hooks,
    Mcp,
    Plugins,
}

impl Section {
    pub fn parse(id: &str) -> Section {
        match id {
            "hooks" => Section::Hooks,
            "mcp" => Section::Mcp,
            "plugins" => Section::Plugins,
            _ => Section::All,
        }
    }
}

pub struct ExtensionsView {
    section: Section,
    pub(super) hooks: Load<Result<HooksModel, ExtError>>,
    pub(super) status: Load<Option<StatusView>>,
    pub(super) mcp: Load<Vec<McpView>>,
    pub(super) busy: Option<String>,
    pub(super) ran: Option<(String, Result<Ran, ExtError>)>,
    pub(super) project: Option<String>,
    pub(super) user_only: bool,
    round: u64,
    pub(super) failure: Option<String>,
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
        ExtensionsView::for_project(None, cx)
    }

    pub fn for_project(dir: Option<String>, cx: &mut Context<Self>) -> ExtensionsView {
        let mut v = ExtensionsView { section: Section::All, hooks: Load::Idle, status: Load::Idle, mcp: Load::Idle, busy: None, ran: None, project: ex::project_dir(dir), user_only: false, round: 0, failure: None };
        v.reload(cx);
        v
    }

    pub fn set_section(&mut self, section: Section, cx: &mut Context<Self>) {
        if self.section != section {
            self.section = section;
            cx.notify();
        }
    }

    pub fn count(&self, id: &str) -> Option<usize> {
        match Section::parse(id) {
            Section::Hooks => self.hooks_model().map(|m| m.rows.len()),
            Section::Mcp => Some(self.mcp().len()),
            _ => None,
        }
    }

    pub(super) fn head(&self, key: &str, cx: &App) -> Div {
        if self.section == Section::All { group(t(cx, key), cx) } else { div().flex().flex_col().gap(Space::XL).min_w_0() }
    }

    pub fn dir(&self) -> Option<&str> {
        self.project.as_deref().filter(|_| !self.user_only)
    }

    pub fn project(&self) -> Option<&str> {
        self.project.as_deref()
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.round += 1;
        let round = self.round;
        let args = ex::list_args(self.dir());
        self.hooks = Load::Loading;
        self.status = Load::Loading;
        self.mcp = Load::Loading;
        self.reload_hooks(cx);
        channels::request(cx, ex::EXT_STATUS, args.clone(), move |this, r, cx| {
            if this.round == round {
                this.status = Load::from_reply(r, ex::parse_status);
                cx.notify();
            }
        });
        channels::request(cx, ex::EXT_MCP, [args, vec![Value::Bool(false)]].concat(), move |this, r, cx| {
            if this.round == round {
                this.mcp = Load::from_reply(r, ex::parse_mcp);
                cx.notify();
            }
        });
        cx.notify();
    }

    pub fn set_project(&mut self, dir: Option<String>, cx: &mut Context<Self>) {
        let dir = ex::project_dir(dir);
        if self.project != dir {
            self.project = dir;
            self.user_only = false;
            self.switched(cx);
        }
    }

    pub fn show_user_only(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.user_only != on && self.busy.is_none() {
            self.user_only = on;
            self.switched(cx);
        }
    }

    fn switched(&mut self, cx: &mut Context<Self>) {
        self.ran = None;
        self.failure = None;
        self.reload(cx);
    }

    pub fn toggle_hook(&mut self, id: &str, on: bool, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(id.to_owned());
        self.failure = None;
        cx.notify();
        channels::request(cx, ex::HOOKS_TOGGLE, ex::toggle_args(id, on, self.dir()), |this, r, cx| {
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
        let round = self.round;
        channels::request(cx, ex::HOOKS_LIST, ex::list_args(self.dir()), move |this, r, cx| {
            if this.round == round {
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
        channels::request(cx, ex::HOOKS_TEST, ex::test_args(id, self.dir()), move |this, r, cx| {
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

impl ExtensionsView {
    fn scope_chips(&self, cx: &mut Context<Self>) -> Option<Div> {
        let name = SharedString::from(core_vm::workspace::model::folder_name(self.project()?));
        let user = kit::filter_chip("ext-scope-user", None, t(cx, "w6.ext.source.user"), None, self.user_only, cx).on_click(cx.listener(|this, _, _, cx| this.show_user_only(true, cx)));
        let project = kit::filter_chip("ext-scope-project", None, name, None, !self.user_only, cx).on_click(cx.listener(|this, _, _, cx| this.show_user_only(false, cx)));
        Some(div().debug_selector(|| "ext-scope".into()).flex().flex_wrap().gap(Space::SM).child(project).child(user))
    }
}

impl Render for ExtensionsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut col = div().debug_selector(|| "ext-root".into()).flex().flex_col().gap(S::GROUP_GAP);
        col = col.children(self.scope_chips(cx));
        let on = |s: Section| self.section == Section::All || self.section == s;
        let (hooks, plugins, mcp) = (on(Section::Hooks), on(Section::Plugins), on(Section::Mcp));
        if hooks {
            col = col.child(self.hooks_group(cx));
        }
        if plugins {
            col = col.child(self.plugins_group(cx));
        }
        if mcp {
            col = col.child(self.mcp_group(cx));
        }
        if let Some(key) = self.failure.clone() {
            col = col.child(kit::notice(t_args(cx, &key, &[("detail", String::new())]), cx));
        }
        col
    }
}
