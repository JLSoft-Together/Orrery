use gpui::{AppContext, IntoElement, TestAppContext, point, px, size};
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::vm::dto::Event;
use orrery_win::vm::fixture_orbit::{churn, load};
use orrery_win::vm::machines::MachineInfo;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::orbit::{OrbitFilter, build_sessions, machines_of};
use orrery_win::vm::orbit_lanes::{lanes, rows};
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::vm::source::SourceMsg;
use orrery_win::vm::state::MonitorState;
use orrery_win::window::main_win::install_globals;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

const SESSIONS: usize = 30;
const AGENTS: usize = 6;
const ROUNDS: u32 = 40;
const DERIVE_BUDGET: Duration = Duration::from_millis(25);
const FRAME_BUDGET: Duration = Duration::from_millis(60);

fn loaded() -> Vec<Event> {
    let (snap, spans) = load(jiff::Timestamp::now(), SESSIONS, AGENTS);
    vec![Event::Snapshot(Box::new(snap)), Event::ToolSpans(spans)]
}

#[test]
fn derive_30x6_fits_budget() {
    let mut state = MonitorState::default();
    for e in loaded() {
        state.apply(e);
    }
    let local = MachineInfo::local();
    let now = jiff::Timestamp::now();
    let start = Instant::now();
    let mut rows_n = 0;
    for _ in 0..ROUNDS {
        let s = build_sessions(&machines_of(&local, &state, &[]), &HashSet::new(), now);
        let l = lanes(&s, &OrbitFilter::default());
        rows_n = rows(&s, &l, &HashSet::new()).len();
    }
    let per = start.elapsed() / ROUNDS;
    eprintln!("orbit derive 30x6: {per:?} per update, {rows_n} rows");
    assert!(rows_n > SESSIONS);
    assert!(per < DERIVE_BUDGET, "derive took {per:?}");
}

#[gpui::test]
fn orbit_update_and_frame_30x6(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|_| VmModel::empty());
    vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(loaded())], cx));
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, cx) = cx.add_window_view(|window, cx| Root::new(vm.clone(), services, window, cx));
    root.update_in(cx, |r, window, cx| {
        r.show_page(Page::Orbit, window, cx);
        r.show_in_orbit("L01", window, cx);
    });
    cx.run_until_parked();
    let draw = |cx: &mut gpui::VisualTestContext| {
        let r = root.clone();
        cx.draw(point(px(0.0), px(0.0)), size(px(1440.0), px(900.0)), move |_, _| r.into_any_element());
    };
    draw(cx);
    let (mut update, mut frame) = (Duration::ZERO, Duration::ZERO);
    for tick in 1..=u64::from(ROUNDS) {
        let t0 = Instant::now();
        vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(churn(jiff::Timestamp::now(), tick, SESSIONS, AGENTS))], cx));
        cx.run_until_parked();
        let t1 = Instant::now();
        draw(cx);
        update += t1 - t0;
        frame += t1.elapsed();
    }
    let (u, f) = (update / ROUNDS, frame / ROUNDS);
    eprintln!("orbit 30x6: update {u:?}, frame {f:?} (debug build)");
    let rows = root.read_with(cx, |r, cx| r.orbit().map(|o| o.read(cx).data().rows.len()).unwrap_or(0));
    assert!(rows > SESSIONS * 2);
    assert!(u < FRAME_BUDGET && f < FRAME_BUDGET, "update {u:?} frame {f:?}");
}

#[gpui::test]
fn board_and_rail_modes_30x6(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|_| VmModel::empty());
    vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(loaded())], cx));
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, cx) = cx.add_window_view(|window, cx| Root::new(vm.clone(), services, window, cx));
    root.update_in(cx, |r, window, cx| {
        r.show_page(Page::Orbit, window, cx);
        if let Some(o) = r.orbit().cloned() {
            o.update(cx, |o, cx| o.set_board_mode(true, cx));
        }
        r.rail().update(cx, |rv, cx| rv.set_mode(orrery_win::vm::prefs::RailMode::Compact, cx));
    });
    cx.run_until_parked();
    let draw = |cx: &mut gpui::VisualTestContext| {
        let r = root.clone();
        cx.draw(point(px(0.0), px(0.0)), size(px(1440.0), px(900.0)), move |_, _| r.into_any_element());
    };
    draw(cx);
    let mut total = Duration::ZERO;
    for tick in 1..=u64::from(ROUNDS) {
        let t0 = Instant::now();
        vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(churn(jiff::Timestamp::now(), tick, SESSIONS, AGENTS))], cx));
        cx.run_until_parked();
        draw(cx);
        total += t0.elapsed();
    }
    let per = total / ROUNDS;
    eprintln!("board 30x6: update + frame {per:?} (debug build)");
    let n = root.read_with(cx, |r, cx| r.orbit().map(|o| o.read(cx).data().board.total()).unwrap_or(0));
    assert_eq!(n, SESSIONS);
    assert!(per < FRAME_BUDGET, "board took {per:?}");
}
