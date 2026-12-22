use gpui::{
    AppContext, Bounds, DevicePixels, Entity, Font, FontId, FontMetrics, FontRun, GlyphId, LineLayout, NoopTextSystem, Pixels, PlatformTextSystem, RenderGlyphParams, Size, TestAppContext, TestDispatcher,
    TextRenderingMode, VisualTestContext, px, size,
};
use orrery_win::app::commands::{PaletteKind, ToolCmd};
use orrery_win::app::os_hub::tray_waiting;
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::launch::agent_choice::AgentChoice;
use orrery_win::features::launch::restore_view::RestorePickerView;
use orrery_win::features::launch::switcher::SwitchEntry;
use orrery_win::features::launch::model::WorktreeMode;
use orrery_win::features::launch::{AgentChoiceView, ProjectSwitcherView};
use orrery_win::features::orbit::{GroupBy, OrbitView};
use core_vm::workspace::store::LastProject;
use orrery_win::vm::dto::{Event, Resources, UsageBucket};
use orrery_win::vm::dto_marks::{PortConflict, PortHolder};
use orrery_win::vm::git::GitWorktree;
use orrery_win::vm::fixture_orbit::load;
use orrery_win::vm::machines::{AnswerChoice, PendingQuestion, QuestionKind, Questions, SessionRef};
use orrery_win::vm::model::VmModel;
use orrery_win::vm::notify::{NotifyEvent, NotifyKind};
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::vm::share::{self, MemoryShare};
use orrery_win::vm::source::SourceMsg;
use orrery_win::vm::status::Status;
use orrery_win::vm::worktrees::WorktreeTable;
use orrery_win::window::main_win::install_globals;
use std::borrow::Cow;
use std::sync::{Arc, Mutex};

const SECRET: &str = "qzx";

type Drawn = Arc<Mutex<Vec<String>>>;

struct Spy(NoopTextSystem, Drawn);

impl PlatformTextSystem for Spy {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> gpui::Result<()> {
        self.0.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        self.0.all_font_names()
    }
    fn font_id(&self, font: &Font) -> gpui::Result<FontId> {
        self.0.font_id(font)
    }
    fn font_metrics(&self, font: FontId) -> FontMetrics {
        self.0.font_metrics(font)
    }
    fn typographic_bounds(&self, font: FontId, glyph: GlyphId) -> gpui::Result<Bounds<f32>> {
        self.0.typographic_bounds(font, glyph)
    }
    fn advance(&self, font: FontId, glyph: GlyphId) -> gpui::Result<Size<f32>> {
        self.0.advance(font, glyph)
    }
    fn glyph_for_char(&self, font: FontId, ch: char) -> Option<GlyphId> {
        self.0.glyph_for_char(font, ch)
    }
    fn glyph_raster_bounds(&self, params: &RenderGlyphParams) -> gpui::Result<Bounds<DevicePixels>> {
        self.0.glyph_raster_bounds(params)
    }
    fn rasterize_glyph(&self, params: &RenderGlyphParams, bounds: Bounds<DevicePixels>) -> gpui::Result<(Size<DevicePixels>, Vec<u8>)> {
        self.0.rasterize_glyph(params, bounds)
    }
    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        self.1.lock().unwrap().push(text.to_owned());
        self.0.layout_line(text, font_size, runs)
    }
    fn recommended_rendering_mode(&self, font: FontId, size: Pixels) -> TextRenderingMode {
        self.0.recommended_rendering_mode(font, size)
    }
}

fn app(shared: bool) -> (TestAppContext, Drawn) {
    let drawn = Drawn::default();
    let cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, Arc::new(Spy(NoopTextSystem::new(), drawn.clone())));
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        share::install(Arc::new(MemoryShare::default()), cx);
        if shared {
            share::toggle(cx);
        }
    });
    (cx, drawn)
}

fn secret_vm(cx: &mut TestAppContext) -> Entity<VmModel> {
    let vm = cx.new(|_| VmModel::empty());
    let (mut snap, spans) = load(jiff::Timestamp::now(), 6, 2);
    for t in &mut snap.terminals {
        t.title = format!("{SECRET}-title-{}", t.id);
        t.cwd = Some(format!("/w/{SECRET}-proj"));
        t.git_branch = Some(format!("{SECRET}-branch"));
        t.note = Some(format!("{SECRET}-note"));
        if t.status == "waiting" {
            t.waiting_for = Some(format!("{SECRET}-wait"));
        }
    }
    for a in &mut snap.agents {
        if a.role == "subagent" {
            a.description = Some(format!("{SECRET}-agent"));
        }
    }
    let resources = Resources { totals: None, conflicts: vec![PortConflict { port: 4123, session_id: "L01".into(), at: jiff::Timestamp::now().as_millisecond() as f64, holder: Some(PortHolder { pid: 7, name: "node".into(), session_id: Some("L02".into()) }) }] };
    let bucket = UsageBucket { key: "k".into(), day: jiff::Zoned::now().date().to_string(), model: "recap-model".into(), project: format!("/w/{SECRET}-proj"), messages: 1, input: 10, output: 5, ..Default::default() };
    let trees = [GitWorktree { path: format!("/w/{SECRET}-proj"), branch: Some("main".into()), bare: false, detached: false }, GitWorktree { path: format!("/w/{SECRET}-tree"), branch: Some(format!("{SECRET}-side")), bare: false, detached: false }];
    let waiting = snap.terminals.iter().find(|t| t.status == "waiting").map(|t| t.id.clone()).expect("waiting");
    let mut questions = Questions::default();
    questions.insert(
        waiting.clone(),
        PendingQuestion {
            id: "q1".into(),
            session_id: waiting,
            kind: QuestionKind::Permission,
            prompt: format!("{SECRET}-ask"),
            detail: Some(format!("{SECRET}-detail")),
            choices: vec![AnswerChoice::new("1", "Yes"), AnswerChoice::new("2", &format!("Yes, run {SECRET}-cmd")), AnswerChoice::new("3", &format!("{SECRET}-option"))],
        },
    );
    vm.update(cx, |m, cx| {
        m.worktrees.table.merge(WorktreeTable::entries_from(&trees));
        m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap)), Event::ToolSpans(spans), Event::UsageUpdated(vec![bucket]), Event::Resources(resources)])], cx);
        m.set_machines(Vec::new(), questions, cx);
    });
    cx.run_until_parked();
    vm
}

fn rooted(cx: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let shared = cx.update(|cx| share::is_on(cx));
    let vm = secret_vm(cx);
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    services.share.set(shared);
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.simulate_resize(size(px(1600.0), px(1000.0)));
    vcx.run_until_parked();
    (root, vcx)
}

fn page(root: &Entity<Root>, p: Page, cx: &mut VisualTestContext) {
    root.update_in(cx, |r, window, cx| r.show_page(p, window, cx));
    cx.run_until_parked();
}

fn orbit(root: &Entity<Root>, cx: &mut VisualTestContext, with: impl FnOnce(&mut OrbitView, &mut gpui::Context<OrbitView>)) {
    page(root, Page::Orbit, cx);
    let view = root.read_with(cx, |r, _| r.orbit().cloned().expect("orbit"));
    view.update(cx, |o, cx| {
        o.set_board_mode(true, cx);
        with(o, cx);
    });
    cx.run_until_parked();
}

fn waiting_ref() -> SessionRef {
    SessionRef { machine: "local".into(), id: "L01".into() }
}

fn surface(name: &str, cx: &mut TestAppContext) {
    match name {
        "restore" => {
            let project = LastProject { key: "p1".into(), cwd: Some(format!("/w/{SECRET}-proj")), sessions: 2 };
            let (_, vcx) = cx.add_window_view(|_, cx| RestorePickerView::new(vec![project], false, &Default::default(), cx));
            vcx.run_until_parked();
        }
        "switcher" => {
            let entry = SwitchEntry { machine: "local".into(), path: format!("/w/{SECRET}-proj"), name: format!("{SECRET}-proj"), branch: Some(format!("{SECRET}-branch")), sessions: 1, needs: 0, open: true };
            let (_, vcx) = cx.add_window_view(|_, cx| ProjectSwitcherView::new(vec![entry], cx));
            vcx.run_until_parked();
        }
        "agent choice" => {
            let choice = AgentChoice { id: "t1".into(), title: format!("{SECRET}-title"), project: format!("{SECRET}-proj"), status: Status::Working };
            let (_, vcx) = cx.add_window_view(|_, cx| AgentChoiceView::new(vec![choice], cx));
            vcx.run_until_parked();
        }
        _ => {
            let (root, vcx) = rooted(cx);
            match name {
                "rail and panes" => page(&root, Page::Workspace, vcx),
                "inbox" => page(&root, Page::Inbox, vcx),
                "history" => page(&root, Page::History, vcx),
                "resources" => {
                    root.update_in(vcx, |r, window, cx| r.run_tool(ToolCmd::Resources, window, cx));
                    vcx.run_until_parked();
                }
                "queue" => {
                    root.update_in(vcx, |r, window, cx| r.open_queue("L01".into(), window, cx));
                    vcx.run_until_parked();
                }
                "palette jump" => {
                    root.update_in(vcx, |r, window, cx| r.open_palette(PaletteKind::Jump, window, cx));
                    vcx.run_until_parked();
                }
                "palette projects" => {
                    root.update_in(vcx, |r, window, cx| r.open_palette(PaletteKind::Projects, window, cx));
                    vcx.run_until_parked();
                }
                "banners" => {
                    let now = jiff::Timestamp::now();
                    page(&root, Page::Workspace, vcx);
                    root.update(vcx, |r, cx| {
                        r.away_left_at(now - jiff::SignedDuration::from_mins(10), cx);
                        r.away_back_at(now, cx);
                        assert!(r.away_summary().is_some());
                    });
                    vcx.run_until_parked();
                }
                "recap" => {
                    root.update_in(vcx, |r, window, cx| r.open_recap(window, cx));
                    vcx.run_until_parked();
                }
                "new session" | "new session worktrees" => {
                    root.update_in(vcx, |r, window, cx| r.open_launcher_in(Some(format!("/w/{SECRET}-proj")), window, cx));
                    vcx.run_until_parked();
                    let view = root.read_with(vcx, |r, _| r.launcher().cloned().expect("launcher"));
                    let mode = if name == "new session" { WorktreeMode::New } else { WorktreeMode::Existing };
                    view.update_in(vcx, |v, window, cx| v.set_mode(mode, window, cx));
                    vcx.run_until_parked();
                }
                "orbit board" => orbit(&root, vcx, |_, _| {}),
                "orbit projects and detail" => {
                    let r = waiting_ref();
                    orbit(&root, vcx, |o, cx| {
                        o.set_group_by(GroupBy::Project, cx);
                        o.select(Some(r), cx);
                    });
                }
                "orbit compact" => orbit(&root, vcx, |o, cx| o.set_compact(true, cx)),
                "orbit commands" => orbit(&root, vcx, |o, cx| o.toggle_commands(cx)),
                "orbit note" => {
                    let r = waiting_ref();
                    orbit(&root, vcx, |o, cx| o.start_note(r, cx));
                }
                other => panic!("unknown surface {other}"),
            }
        }
    }
}

fn painted(name: &str, shared: bool) -> Vec<String> {
    let (mut cx, drawn) = app(shared);
    surface(name, &mut cx);
    cx.update(|cx| cx.windows().iter().for_each(|w| drop(w.update(cx, |_, window, _| window.remove_window()))));
    cx.run_until_parked();
    cx.quit();
    drawn.lock().map(|d| d.clone()).unwrap_or_default()
}

#[test]
fn every_drawn_surface_hides_session_text_while_sharing() {
    let os = orrery_win::ui::i18n::os_name();
    let jump = format!("Local {os} / qzx-proj / qzx-title");
    let projects = format!("qzx-proj / Local {os}");
    let surfaces = [
        ("rail and panes", "qzx-title-L00"),
        ("inbox", "qzx-ask"),
        ("history", "Recent sessions"),
        ("resources", "PID"),
        ("queue", "Queue: qzx-title"),
        ("palette jump", &jump),
        ("palette projects", &projects),
        ("orbit board", "Orbit"),
        ("orbit projects and detail", "qzx-proj / qzx-branch, "),
        ("orbit compact", "qzx-wait"),
        ("orbit commands", "Failed"),
        ("switcher", "qzx-branch"),
        ("agent choice", "qzx-title"),
        ("orbit note", "qzx-note"),
        ("restore", "qzx-proj"),
        ("banners", "4123"),
        ("recap", "recap-model"),
        ("new session", "from qzx-proj"),
        ("new session worktrees", "qzx-side"),
    ];
    let mut failed = Vec::new();
    for (name, marker) in surfaces {
        let open = painted(name, false);
        if !open.iter().any(|s| s.contains(marker)) || !open.iter().any(|s| s.contains(SECRET)) {
            failed.push(format!("{name}: {marker} is not drawn when sharing is off"));
        }
        let leaks: Vec<String> = painted(name, true).into_iter().filter(|s| s.to_lowercase().contains(SECRET)).collect();
        if !leaks.is_empty() {
            failed.push(format!("{name}: {leaks:?}"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn toasts_and_tray_hide_session_text_while_sharing() {
    for shared in [false, true] {
        let (mut cx, _) = app(shared);
        let vm = secret_vm(&mut cx);
        let mut texts = Vec::new();
        cx.update(|cx| {
            let model = vm.read(cx);
            for row in tray_waiting(model, share::is_on(cx)).rows {
                texts.extend([row.project, row.question]);
            }
            for input in orrery_win::app::notify_hub::inputs(model) {
                let e = NotifyEvent { session: input.session, project: input.project, title: input.title, kind: NotifyKind::Waiting, detail: input.waiting_for };
                let n = orrery_win::app::notify_hub::render(&e, 0, 1, cx);
                texts.extend([n.title, n.body]);
            }
        });
        let found = texts.iter().any(|s| s.to_lowercase().contains(SECRET));
        assert_eq!(found, !shared, "{texts:?}");
        cx.quit();
    }
}
