use super::apk::{self, ApkInfo, ApkNote};
use super::view::{RunTab, RunTool, RunUiEvent, RunView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::Load;
use crate::vm::run_dto::{RunPhase, RunState};
use crate::vm::status::Status;
use gpui::{AnyElement, App, Context, Div, IntoElement, Render, SharedString, Window, div, prelude::*, uniform_list};
use std::ops::Range;

fn phase_key(p: RunPhase) -> &'static str {
    match p {
        RunPhase::Idle => "run.phase.idle",
        RunPhase::Building => "run.phase.building",
        RunPhase::Installing => "run.phase.installing",
        RunPhase::Running => "run.phase.running",
        RunPhase::Stopped => "run.phase.stopped",
        RunPhase::Failed => "run.phase.failed",
    }
}

fn phase_status(p: RunPhase) -> Status {
    match p {
        RunPhase::Building | RunPhase::Installing | RunPhase::Running => Status::Working,
        RunPhase::Failed => Status::Error,
        RunPhase::Stopped => Status::Done,
        RunPhase::Idle => Status::Idle,
    }
}

fn load_note<T>(l: &Load<T>, cx: &App) -> Option<Div> {
    match l {
        Load::Failed(e) => Some(kit::notice(t_args(cx, e.key(), &[("detail", e.detail())]), cx)),
        Load::Loading => Some(kit::shimmer(1, cx)),
        _ => None,
    }
}

impl RunView {
    fn header(&self, cx: &mut Context<Self>) -> Div {
        let root = self.root.clone().unwrap_or_else(|| t(cx, "run.noRoot").to_string());
        let projects =
            self.detect.ready().and_then(|d| d.as_ref()).map(|d| d.projects.iter().map(|p| format!("{} ({})", p.name, p.kind)).collect::<Vec<_>>().join(", ")).unwrap_or_default();
        div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::icon(Icon::Folder, Tone::Secondary, cx))
            .child(div().flex_1().min_w_0().flex().flex_col().child(kit::truncate(SharedString::from(root))).child(kit::caption(SharedString::from(projects), cx)))
            .child(
                kit::button("run-redetect", Some(Icon::Refresh), t(cx, "run.redetect"), ButtonKind::Ghost, self.root.is_some(), cx)
                    .on_click(cx.listener(|this, _, _, cx| this.redetect(cx))),
            )
            .child(
                kit::button("run-release", Some(Icon::Download), t(cx, "release.open"), ButtonKind::Secondary, self.root.is_some(), cx)
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(RunUiEvent::Release))),
            )
    }

    fn tools(&self, cx: &mut Context<Self>) -> Div {
        let on = self.root.is_some();
        let mut row = div().flex().flex_wrap().items_center().gap(Space::MD);
        for (tool, id, icon, key) in [
            (RunTool::Config, "run-tool-config", Icon::Gear, "run.tools.config"),
            (RunTool::Env, "run-tool-env", Icon::Key, "run.tools.env"),
            (RunTool::I18n, "run-tool-i18n", Icon::Globe, "run.tools.i18n"),
            (RunTool::Layout, "run-tool-layout", Icon::Layout, "run.tools.layout"),
            (RunTool::Drawable, "run-tool-drawable", Icon::FileImage, "run.tools.drawable"),
            (RunTool::Flutter, "run-tool-flutter", Icon::Phone, "run.tools.flutter"),
            (RunTool::History, "run-tool-history", Icon::History, "run.tools.history"),
            (RunTool::Toolchain, "run-tool-toolchain", Icon::Tool, "run.tools.toolchain"),
            (RunTool::Scripts, "run-tool-scripts", Icon::Terminal, "run.tools.scripts"),
            (RunTool::Libs, "run-tool-libs", Icon::Download, "run.tools.libs"),
            (RunTool::ReleaseCheck, "run-tool-release-check", Icon::Checklist, "run.tools.releaseCheck"),
            (RunTool::Shots, "run-tool-shots", Icon::Device, "run.tools.shots"),
            (RunTool::Import, "run-tool-import", Icon::Download, "run.tools.import"),
            (RunTool::BuildCheck, "run-tool-build-check", Icon::Checklist, "run.tools.buildCheck"),
            (RunTool::ApkCompare, "run-tool-apk-compare", Icon::Phone, "run.tools.apkCompare"),
        ] {
            row = row.child(kit::button(id, Some(icon), t(cx, key), ButtonKind::Ghost, on, cx).on_click(cx.listener(move |this, _, _, cx| this.open_tool(tool, cx))));
        }
        row.child(kit::button("run-emulators", Some(Icon::Desktop), t(cx, "run.tools.emulators"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(RunUiEvent::Emulators))))
            .child(kit::button("run-clean-build", Some(Icon::Trash), t(cx, "run.tools.clean"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(RunUiEvent::Clean))))
    }

    fn picker(&self, cx: &mut Context<Self>) -> Div {
        let mut cfg = kit::section(t(cx, "run.configs"), cx);
        match &self.configs {
            Load::Ready(cs) if cs.is_empty() => cfg = cfg.child(kit::caption(t(cx, "run.noConfigs"), cx)),
            Load::Ready(cs) => {
                let mut seg = kit::segmented(cx);
                for (i, c) in cs.iter().enumerate() {
                    let id = c.id.clone();
                    seg = seg.child(kit::segment(("run-config", i), SharedString::from(c.name.clone()), self.config.as_deref() == Some(c.id.as_str()), cx).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.config = Some(id.clone());
                            cx.notify();
                        },
                    )));
                }
                cfg = cfg.child(seg);
            }
            other => cfg = cfg.children(load_note(other, cx)),
        }
        let mut dev = kit::section(t(cx, "run.device"), cx);
        match &self.devices {
            Load::Ready(ds) if ds.is_empty() => dev = dev.child(kit::caption(t(cx, "run.noDevices"), cx)),
            Load::Ready(ds) => {
                let mut seg = kit::segmented(cx);
                for (i, d) in ds.iter().enumerate() {
                    let id = d.id.clone();
                    seg = seg.child(kit::segment(("run-device", i), SharedString::from(d.name.clone()), self.device.as_deref() == Some(d.id.as_str()), cx).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.device = Some(id.clone());
                            cx.notify();
                        },
                    )));
                }
                dev = dev.child(seg);
            }
            other => dev = dev.children(load_note(other, cx)),
        }
        div().flex().flex_wrap().gap(Space::X3L).child(cfg).child(dev)
    }

    fn bar(&self, cx: &mut Context<Self>) -> Div {
        let phase = self.tracker.phase();
        let live = self.session_id().is_some();
        let can_run = self.config.is_some() && !live;
        let flutter = self.tracker.current().is_some_and(|s| s.run_type == "flutter");
        let mut row = div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::button("run-start", Some(Icon::Play), t(cx, "run.start"), ButtonKind::Primary, can_run, cx).on_click(cx.listener(|this, _, _, cx| this.start(cx))))
            .child(kit::button("run-stop", Some(Icon::Stop), t(cx, "run.stop"), ButtonKind::Secondary, live, cx).on_click(cx.listener(|this, _, _, cx| this.stop(cx))));
        if flutter {
            row = row
                .child(
                    kit::button("run-hot", Some(Icon::Refresh), t(cx, "run.hotReload"), ButtonKind::Secondary, live, cx)
                        .on_click(cx.listener(|this, _, _, cx| this.reload(false, cx))),
                )
                .child(
                    kit::button("run-restart", Some(Icon::Undo), t(cx, "run.restart"), ButtonKind::Secondary, live, cx)
                        .on_click(cx.listener(|this, _, _, cx| this.reload(true, cx))),
                );
        }
        let st = phase_status(phase);
        row = row.child(div().flex_1()).child(kit::status_label(st, t(cx, phase_key(phase)), cx));
        let mut col = div().flex().flex_col().gap(Space::SM).child(row);
        if let Some(p) = self.tracker.progress().filter(|_| matches!(phase, RunPhase::Building | RunPhase::Installing)) {
            col = col.child(kit::progress(p, Tone::Status(Status::Working), cx));
        }
        if let Some(e) = &self.error {
            col = col.child(kit::banner(Icon::Error, Status::Error, cx).child(SharedString::from(e.clone())));
        }
        if let Some(apk) = &self.apk {
            col = col.child(self.apk_row(apk, cx));
        }
        col
    }

    fn apk_row(&self, apk: &ApkInfo, cx: &mut Context<Self>) -> Div {
        let label = t_args(cx, "run.apk.ready", &[("app", apk.application_id.clone()), ("variant", apk.variant.clone()), ("size", apk::size_label(apk.size))]);
        let mut row = div().flex().flex_wrap().items_center().gap(Space::MD).child(kit::icon(Icon::Phone, Tone::Secondary, cx)).child(div().flex_1().min_w_0().child(kit::truncate(label))).child(
            kit::button("run-apk-offer", Some(Icon::Send), t(cx, "run.apk.send"), ButtonKind::Secondary, !self.apk_busy, cx).on_click(cx.listener(|this, _, _, cx| this.offer_apk(cx))),
        );
        let note = self.apk_note.as_ref().map(|n| match n {
            ApkNote::Sent(c) => (Status::Done, t_args(cx, "run.apk.sent", &[("n", c.to_string())])),
            ApkNote::Refused(code) => (Status::Waiting, t(cx, apk::refusal_key(code))),
            ApkNote::Failed(d) => (Status::Error, t_args(cx, "run.apk.failed", &[("detail", d.clone())])),
        });
        if let Some((st, text)) = note {
            row = row.child(kit::status_label(st, text, cx));
        }
        row
    }

    fn log_rows(&self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        range
            .filter_map(|i| self.log.get(i).map(|l| (i, l)))
            .map(|(i, l)| {
                let tone = if l.stream == "stderr" || l.level.as_deref() == Some("E") { Tone::Status(Status::Error) } else { Tone::Secondary };
                div().id(("run-log", i)).h(Size::CODE_ROW).px(Space::MD).child(kit::mono(SharedString::from(l.text.clone()), tone, cx).whitespace_nowrap()).into_any_element()
            })
            .collect()
    }

    fn tabs(&self, cx: &mut Context<Self>) -> Div {
        let mut seg = kit::segmented(cx);
        for (tab, key, n) in [(RunTab::Log, "run.tab.log", self.log.len()), (RunTab::Crash, "run.tab.crash", self.crashes.len()), (RunTab::History, "run.tab.history", 0)] {
            let label = if n > 0 { t_args(cx, "run.tab.count", &[("name", t(cx, key).to_string()), ("count", n.to_string())]) } else { t(cx, key) };
            seg = seg.child(kit::segment(SharedString::from(format!("run-tab-{key}")), label, self.tab == tab, cx).on_click(cx.listener(move |this, _, _, cx| {
                this.tab = tab;
                if tab == RunTab::History {
                    this.load_history(cx);
                }
                cx.notify();
            })));
        }
        div().flex().items_center().gap(Space::MD).child(seg).child(div().flex_1()).child(
            kit::button("run-clear", Some(Icon::Trash), t(cx, "run.clear"), ButtonKind::Ghost, !self.log.is_empty(), cx).on_click(cx.listener(|this, _, _, cx| {
                this.log.clear();
                this.crashes.clear();
                cx.notify();
            })),
        )
    }

    fn panel(&self, cx: &mut Context<Self>) -> AnyElement {
        match self.tab {
            RunTab::Log if self.log.is_empty() => kit::empty_state(Icon::Terminal, t(cx, "run.logEmptyTitle"), t(cx, "run.logEmptyBody"), cx).h(Size::LOG_MAX).into_any_element(),
            RunTab::Log => uniform_list("run-log-list", self.log.len(), cx.processor(|this, r: Range<usize>, _, cx| this.log_rows(r, cx))).h(Size::LOG_MAX).into_any_element(),
            RunTab::Crash => {
                let mut col = div().flex().flex_col().gap(Space::SM);
                if self.crashes.is_empty() {
                    col = col.child(kit::caption(t(cx, "run.noCrash"), cx));
                }
                for (i, g) in self.crashes.iter().enumerate() {
                    col = col.child(
                        kit::banner(Icon::Error, Status::Error, cx)
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(kit::truncate(SharedString::from(format!("{} {}", g.exception, g.message))))
                                    .child(kit::caption(t_args(cx, "run.crashCount", &[("count", g.count.to_string())]), cx)),
                            )
                            .child(
                                kit::button(("run-crash-fill", i), Some(Icon::Send), t(cx, "run.fillAgent"), ButtonKind::Secondary, true, cx)
                                    .on_click(cx.listener(move |this, _, _, cx| this.fill_crash(i, cx))),
                            ),
                    );
                }
                col.into_any_element()
            }
            RunTab::History => {
                let mut col = div().flex().flex_col();
                match &self.history {
                    Load::Ready(h) if h.is_empty() => col = col.child(kit::caption(t(cx, "run.noHistory"), cx)),
                    Load::Ready(h) => {
                        for (i, e) in h.iter().enumerate() {
                            let ok = e.exit_code.is_none_or(|c| c == 0);
                            col = col.child(
                                kit::table_row(("run-hist", i), false, cx)
                                    .child(kit::status_icon(if ok { Status::Done } else { Status::Error }, cx))
                                    .child(div().flex_1().min_w_0().child(kit::truncate(SharedString::from(format!("{} {}", e.config, e.device.clone().unwrap_or_default())))))
                                    .child(kit::cell(Size::COL_SM).child(t_args(cx, "run.lines", &[("n", format!("{:.0}", e.lines))])))
                                    .when(e.pinned, |r| r.child(kit::icon(Icon::Pin, Tone::Tertiary, cx))),
                            );
                        }
                    }
                    other => col = col.children(load_note(other, cx)),
                }
                col.into_any_element()
            }
        }
    }
}

impl Render for RunView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let live = self.tracker.current().map(|s| RunState::parse(&s.state).is_some_and(|st| st.is_live())).unwrap_or(false);
        let body: AnyElement = if self.root.is_none() {
            kit::empty_state(Icon::Play, t(cx, "run.noRootTitle"), t(cx, "run.noRoot"), cx).into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(Space::XL)
                .child(self.header(cx))
                .child(self.tools(cx))
                .child(self.picker(cx))
                .child(self.bar(cx))
                .child(self.tabs(cx))
                .child(kit::card(None, cx).p(Space::XS).child(self.panel(cx)))
                .child(kit::caption(t(cx, if live { "run.liveHint" } else { "run.hint" }), cx))
                .into_any_element()
        };
        kit::canvas_fill(cx)
            .debug_selector(|| "page.run".into())
            .flex()
            .flex_col()
            .child(kit::page_header(Icon::Play, t(cx, "run.title"), cx).debug_selector(|| "page.run.head".into()))
            .child(div().id("run-body").flex_1().min_h_0().overflow_y_scroll().p(Space::X3L).child(body))
    }
}
