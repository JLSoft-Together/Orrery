use super::pages::{AboutInfo, SettingsPage, ShortcutItem};
use crate::ui::i18n::{set_locale, t};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone, Wait};
use crate::ui::kit::{InputEvent, TextInput};
use crate::ui::motion;
use crate::ui::theme::{ThemeId, set_theme};
use crate::ui::tokens::parts::SettingsPage as S;
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::{self, ChannelError, ChannelEvent, Load};
use crate::vm::launch::LaunchAgent;
use crate::vm::prefs::{FONT_MAX, FONT_MIN};
use crate::vm::prefs_store;
use crate::window::zoom;
use core_vm::motion::{Ease, Mode};
use gpui::{Animation, AnimationExt, App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, ScrollHandle, SharedString, Subscription, Window, div, prelude::*};
use serde_json::Value;
use std::collections::HashMap;
use ui_base::i18n::Locale;

pub struct SettingsView {
    focus: FocusHandle,
    pub(super) scroll: ScrollHandle,
    pub(super) page: SettingsPage,
    pub(super) shortcuts: Vec<ShortcutItem>,
    pub(super) about: AboutInfo,
    pub(super) data: HashMap<&'static str, Load<Value>>,
    pub(super) busy: Option<&'static str>,
    pub(super) error: Option<ChannelError>,
    pub(super) note: Option<&'static str>,
    pub(super) search: Entity<TextInput>,
    pub(super) query: String,
    pub(super) flash: Option<String>,
    pub(super) env: core_vm::settings::SettingsEnv,
    pub(super) update_wait: Wait,
    pub(super) update_confirm: bool,
    pub(super) restore: super::restore::Restore,
    pub(super) bug: super::bug_report::Bug,
    pub(super) tab: &'static str,
    pub(super) ext: Option<super::page_tabs::ExtHost>,
    pub(super) update_channel: Option<&'static str>,
    pub(super) access_busy: bool,
    pub(super) access_focus: FocusHandle,
    pub(super) grants_busy: bool,
    pub(super) grants_done: bool,
    pub(super) prompt_title: Entity<TextInput>,
    pub(super) prompt_body: Entity<TextInput>,
    pub(super) keys: super::keys_edit::KeyEdit,
    pub(super) setup: super::accounts_setup::Setup,
    pub(super) remote: crate::vm::remote_share::RemoteUi,
    pub(super) remote_tools: super::remote_tools::RemoteTools,
    pub(super) tele_routes: super::telegram_routes::TeleRoutes,
    pub(super) tele_sheet: super::telegram_sheet::TeleSheet,
    pub(super) focus_sub: Option<Subscription>,
    _subs: Vec<Subscription>,
}

impl Focusable for SettingsView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

pub fn locale_id(l: Locale) -> &'static str {
    match l {
        Locale::Vi => "vi",
        _ => "en",
    }
}

pub fn apply_theme(id: ThemeId, cx: &mut App) {
    set_theme(id, cx);
    prefs_store::update(cx, |p| p.theme = Some(id.as_str().to_owned()));
}

pub fn apply_locale(l: Locale, cx: &mut App) {
    set_locale(l, cx);
    prefs_store::update(cx, |p| p.locale = Some(locale_id(l).to_owned()));
}

pub fn step_term_size(delta: i8, cx: &mut App) {
    prefs_store::update(cx, |p| p.term_font = p.term_font.saturating_add_signed(delta).clamp(FONT_MIN, FONT_MAX));
    cx.refresh_windows();
}

impl SettingsView {
    pub fn new(page: SettingsPage, shortcuts: Vec<ShortcutItem>, about: AboutInfo, cx: &mut Context<Self>) -> SettingsView {
        let search = cx.new(|cx| TextInput::new(t(cx, "set.search"), Some(Icon::Search), cx));
        let sub = cx.subscribe(&search, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => {
                this.change_query(q);
                cx.notify();
            }
        });
        let prompt_title = cx.new(|cx| TextInput::new(t(cx, "set.prompts.title"), None, cx));
        let prompt_body = cx.new(|cx| TextInput::new(t(cx, "set.prompts.body"), None, cx));
        let mut subs = vec![sub];
        if let Some(bus) = channels::bus(cx) {
            subs.push(cx.subscribe(&bus, |this, _, ev: &ChannelEvent, cx| {
                this.on_update_event(ev, cx);
                this.on_remote_event(ev, cx);
                this.on_setup_event(ev, cx);
            }));
        }
        let mut v = SettingsView {
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            page,
            shortcuts,
            about,
            data: HashMap::new(),
            busy: None,
            error: None,
            note: None,
            search,
            query: String::new(),
            flash: None,
            env: super::registry::win_env(),
            update_wait: Wait::default(),
            update_confirm: false,
            restore: super::restore::Restore::default(),
            bug: super::bug_report::Bug::default(),
            tab: super::page_tabs::first_tab(page),
            ext: None,
            update_channel: None,
            access_busy: false,
            access_focus: cx.focus_handle().tab_stop(true),
            grants_busy: false,
            grants_done: false,
            prompt_title,
            prompt_body,
            keys: super::keys_edit::KeyEdit::new(cx),
            setup: super::accounts_setup::Setup::new(cx),
            remote: Default::default(),
            remote_tools: super::remote_tools::RemoteTools::new(cx),
            tele_routes: super::telegram_routes::TeleRoutes::new(cx),
            tele_sheet: Default::default(),
            focus_sub: None,
            _subs: subs,
        };
        v.load_page(cx);
        v.refresh_undo(cx);
        v
    }

    pub fn page(&self) -> SettingsPage {
        self.page
    }

    pub fn set_page(&mut self, page: SettingsPage, cx: &mut Context<Self>) {
        if self.page != page {
            self.scroll_top();
            self.remote.log_all = false;
            self.tab = super::page_tabs::first_tab(page);
        }
        self.page = page;
        self.sync_ext(cx);
        self.note = None;
        self.error = None;
        self.remote.created = None;
        self.drop_key_edit();
        self.leave_setup(cx);
        self.remember_page(cx);
        self.load_page(cx);
        cx.notify();
    }

    pub fn set_env(&mut self, env: core_vm::settings::SettingsEnv, cx: &mut Context<Self>) {
        self.env = env;
        cx.notify();
    }

    pub(super) fn row(label: SharedString, control: impl IntoElement, cx: &App) -> gpui::Div {
        div().flex().items_center().justify_between().gap(Space::XL).min_h(crate::ui::tokens::parts::SettingsPage::ROW_MIN_H).child(kit::body(label, cx)).child(control)
    }

    pub(super) fn locale_row(&self, cx: &mut Context<Self>) -> gpui::Div {
        let cur = cx.global::<crate::ui::i18n::I18n>().locale();
        let mut seg = kit::segmented(cx);
        for (l, key) in [(Locale::En, "locale.en"), (Locale::Vi, "locale.vi")] {
            seg = seg.child(
                kit::segment(SharedString::from(format!("set-lang-{}", locale_id(l))), t(cx, key), l == cur, cx).on_click(cx.listener(move |_, _, _, cx| apply_locale(l, cx))),
            );
        }
        Self::row(t(cx, "settings.language"), seg, cx)
    }

    pub(super) fn font_row(&self, cx: &mut Context<Self>) -> gpui::Div {
        let size = prefs_store::get(cx).term_font;
        let ctl = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .child(kit::icon_button("set-font-down", Icon::Minus, cx).on_click(cx.listener(|_, _, _, cx| step_term_size(-1, cx))))
            .child(kit::mono(SharedString::from(size.to_string()), Tone::Primary, cx).w(Size::STEP).text_center())
            .child(kit::icon_button("set-font-up", Icon::Plus, cx).on_click(cx.listener(|_, _, _, cx| step_term_size(1, cx))));
        Self::row(t(cx, "settings.termFont"), ctl, cx)
    }

    pub(super) fn zoom_row(&self, cx: &mut Context<Self>) -> gpui::Div {
        let level = SharedString::from(format!("{}%", zoom::percent(cx).unwrap_or(100)));
        let ctl = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .child(kit::icon_button("set-zoom-down", Icon::Minus, cx).on_click(cx.listener(|_, _, window, cx| zoom::act("out", window, cx))))
            .child(kit::mono(level, Tone::Primary, cx).w(Size::STEP).text_center())
            .child(kit::icon_button("set-zoom-up", Icon::Plus, cx).on_click(cx.listener(|_, _, window, cx| zoom::act("in", window, cx))));
        kit::setting_row(t(cx, "set.zoom"), Some(t(cx, "set.zoomHint")), ctl, cx)
    }

    pub(super) fn agent_row(&self, cx: &mut Context<Self>) -> gpui::Div {
        let cur = prefs_store::get(cx).default_agent;
        let mut seg = kit::segmented(cx);
        for a in LaunchAgent::ALL {
            seg = seg.child(kit::segment(SharedString::from(format!("set-agent-{}", a.id())), t(cx, a.key()), a == cur, cx).on_click(cx.listener(move |_, _, _, cx| {
                prefs_store::update(cx, |p| {
                    p.default_agent = a;
                    p.last_agent = None;
                });
                cx.refresh_windows();
            })));
        }
        Self::row(t(cx, "settings.defaultAgent"), seg, cx)
    }
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content: gpui::AnyElement = if self.query.trim().is_empty() {
            match self.page {
                SettingsPage::General => self.general_page(cx),
                SettingsPage::Appearance => self.appearance_page(cx),
                SettingsPage::Workspace => self.workspace_page(cx),
                SettingsPage::Notify => self.notify_page(cx),
                SettingsPage::Telegram => self.telegram_page(cx),
                SettingsPage::Remote => self.remote_page(cx),
                SettingsPage::Devices => self.devices_page(cx),
                SettingsPage::Accounts => self.accounts_page(cx),
                SettingsPage::Integrations => self.integrations_page(cx),
                SettingsPage::Data => self.data_page(cx),
                SettingsPage::About => self.about_page(cx),
                SettingsPage::Shortcuts => self.shortcuts_page(cx),
            }
        } else {
            self.search_results(cx)
        };
        let content = match self.lock().filter(|_| self.query.trim().is_empty()) {
            Some(lock) => self.locked_view(lock, cx),
            None => content,
        };
        let crumb = self.crumb_bar(cx);
        let head = self.nav_head(cx);
        let nav = self.nav(cx);
        let status = self.status_line(cx);
        let dialog = self.update_dialog(cx).or_else(|| self.restore_dialog(cx)).or_else(|| self.bug_dialog(cx)).or_else(|| self.tele_dialog(cx));
        let searching = !self.query.trim().is_empty();
        let fill = !searching && self.page == SettingsPage::Shortcuts;
        let page_head = (!searching).then(|| self.page_head(cx));
        let column = div()
            .debug_selector(|| "set-column".into())
            .w_full()
            .max_w(S::COLUMN)
            .flex()
            .flex_col()
            .gap(Space::X4L)
            .when(fill, |d| d.h_full())
            .children(status)
            .child(content);
        let body = div()
            .id("settings-body")
            .debug_selector(|| "set-body".into())
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(div().w_full().flex().justify_center().px(S::COLUMN_MARGIN).py(Space::X4L).when(fill, |d| d.h_full()).child(column));
        let shell = kit::canvas_fill(cx)
            .id("settings")
            .key_context("Settings")
            .track_focus(&self.focus)
            .relative()
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                if ev.keystroke.key == "escape" {
                    if this.update_confirm_open() {
                        this.dismiss_install(cx);
                    } else if this.restore_open() {
                        this.cancel_restore(cx);
                    } else if this.tele_sheet_open() {
                        this.close_tele_sheet(cx);
                    } else if this.bug_open() {
                        this.close_bug(cx);
                    } else if this.dismiss_key_edit(window, cx) {
                        cx.notify();
                    } else if !this.query.is_empty() {
                        this.set_query("", cx);
                    } else {
                        cx.emit(SettingsEvent::Back);
                    }
                    cx.stop_propagation();
                } else if ev.keystroke.key == "enter" && !this.query.trim().is_empty() {
                    this.jump_first(cx);
                }
            }))
            .debug_selector(|| "set-shell".into())
            .flex()
            .child(div().flex_none().h_full().flex().flex_col().child(head).child(div().flex_1().min_h_0().flex().child(nav)))
            .child(div().flex_1().min_w_0().h_full().flex().flex_col().child(crumb).children(page_head).child(body))
            .children(dialog);
        match (motion::mode(cx) == Mode::Full).then(|| Animation::new(S::OPEN).with_easing(Ease::Enter.curve())) {
            Some(a) => shell.with_animation("set-enter", a, |d, t| d.top(S::SLIDE * (1.0 - t)).opacity(t)).into_any_element(),
            None => shell.into_any_element(),
        }
    }
}

pub enum SettingsEvent {
    Back,
    ShowTour,
    ShowWhatsNew,
    PairPhone,
    PairDevice,
}

impl EventEmitter<SettingsEvent> for SettingsView {}
