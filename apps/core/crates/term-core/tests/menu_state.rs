use term_core::menu::{parse_term_menu, TermMenu};
use term_core::menu::{
    plan_click, scan_screen, ClickOutcome, Gate, MenuState, Predicted, Screen, ScreenAsk,
    TermCursor, CLICK_PREDICT_MS, HIDDEN_MENU_THROTTLE_MS, MENU_THROTTLE_MS,
};

fn screen(lines: &[&str], at_bottom: bool) -> Screen {
    Screen::plain(
        lines.iter().map(|s| s.to_string()).collect(),
        TermCursor { x: 0, y: 0 },
        at_bottom,
    )
}

fn permission(selected: usize) -> Screen {
    let mark = |n: usize| if n == selected { "❯" } else { " " };
    let l1 = format!("{} 1. Yes", mark(1));
    let l2 = format!("{} 2. Yes, and don't ask again", mark(2));
    let l3 = format!("{} 3. No", mark(3));
    screen(
        &["Do you want to proceed?", &l1, &l2, &l3, "Esc to cancel"],
        true,
    )
}

const ON: Gate = Gate {
    enabled: true,
    observe: false,
};

#[test]
fn constants_match_ts() {
    assert_eq!(MENU_THROTTLE_MS, 100);
    assert_eq!(HIDDEN_MENU_THROTTLE_MS, 1000);
    assert_eq!(CLICK_PREDICT_MS, 500);
}

#[test]
fn schedule_is_single_shot_and_throttled() {
    let mut s = MenuState::new();
    s.schedule(0, MENU_THROTTLE_MS);
    s.schedule(50, MENU_THROTTLE_MS);
    assert_eq!(s.deadline(), Some(100));
    assert!(s.poll(99, ON, || permission(1)).is_none());
    assert!(s.menu().is_none());
    let t = s.poll(100, ON, || permission(1)).unwrap();
    assert!(t.menu_changed);
    assert!(s.menu().is_some());
    assert_eq!(s.deadline(), None);
    s.schedule(150, MENU_THROTTLE_MS);
    assert_eq!(s.deadline(), Some(250));
}

#[test]
fn hidden_interval_is_one_second() {
    let mut s = MenuState::new();
    s.schedule(10, HIDDEN_MENU_THROTTLE_MS);
    assert!(!s.due(1009));
    assert!(s.due(1010));
}

#[test]
fn same_screen_does_not_report_change() {
    let mut s = MenuState::new();
    assert!(s.refresh(ON, || permission(1)).menu_changed);
    assert!(!s.refresh(ON, || permission(1)).menu_changed);
    assert!(s.refresh(ON, || permission(2)).menu_changed);
}

#[test]
fn bar_only_at_bottom_and_when_enabled() {
    let mut s = MenuState::new();
    let mut scrolled = permission(1);
    scrolled.at_bottom = false;
    s.refresh(ON, || scrolled);
    assert!(s.menu().is_none());
    s.refresh(ON, || permission(1));
    assert!(s.menu().is_some());
    let t = s.refresh(
        Gate {
            enabled: false,
            observe: false,
        },
        || panic!("no read when idle"),
    );
    assert!(t.menu_changed);
    assert!(s.menu().is_none());
}

#[test]
fn observe_keeps_seen_without_bar() {
    let mut s = MenuState::new();
    let t = s.refresh(
        Gate {
            enabled: false,
            observe: true,
        },
        || permission(1),
    );
    assert!(t.seen_changed && !t.menu_changed);
    assert!(s.menu().is_none());
    assert_eq!(s.seen().unwrap().question, "Do you want to proceed?");
}

#[test]
fn unconfident_menu_is_ignored() {
    let mut s = MenuState::new();
    let none_selected = screen(&["Pick?", "  1. A", "  2. B", "Esc to cancel"], true);
    s.refresh(ON, || none_selected);
    assert!(s.menu().is_none());
}

#[test]
fn a_screen_is_clear_only_with_an_empty_input_box_and_no_sign_of_a_menu() {
    let ask = |lines: &[&str]| scan_screen(&screen(lines, true)).0;
    assert_eq!(ask(&["", "  "]), ScreenAsk::Unread);
    assert_eq!(scan_screen(&permission(1)).0, ScreenAsk::Menu);
    let rule = "──────────";
    assert_eq!(
        ask(&[
            "● Which port should I use?",
            "  1. Keep 3000",
            "  2. Move to 4000",
            rule,
            "❯ ",
            rule,
            "  ⏵⏵ accept edits on (shift+tab to cycle)",
        ]),
        ScreenAsk::Clear
    );
    for unsure in [
        &["Which file?", "❯ "][..],
        &["Pick a colour", "❯ Red", "  Blue"][..],
        &["Pick?", "  1. A", "  2. B", "Esc to cancel"][..],
        &["Pick?", "❯ 1. A", "  2. B", "some text under it"][..],
        &["Pick one", "  A", "Tab/Arrow keys to navigate"][..],
        &["☐ Port  ☐ Host  ✔ Submit", "free text"][..],
        &["Overwrite file? [y/N]"][..],
    ] {
        assert_eq!(ask(unsure), ScreenAsk::Unsure, "{unsure:?}");
    }
}

#[test]
fn the_ask_state_follows_the_screen_and_is_unread_again_after_detach() {
    let observe = Gate {
        enabled: false,
        observe: true,
    };
    let mut s = MenuState::new();
    assert_eq!(s.ask(), ScreenAsk::Unread);
    let idle = |said: &str| screen(&[said, "──────────", "❯ ", "──────────"], true);
    assert!(s.refresh(observe, || idle("hello")).ask_changed);
    assert_eq!(s.ask(), ScreenAsk::Clear);
    assert!(!s.refresh(observe, || idle("again")).ask_changed);
    assert!(s.refresh(observe, || permission(1)).ask_changed);
    assert!(s.detach().ask_changed);
    assert_eq!(s.ask(), ScreenAsk::Unread);
}

#[test]
fn dispose_stops_everything() {
    let mut s = MenuState::new();
    s.refresh(ON, || permission(1));
    let t = s.dispose();
    assert!(t.menu_changed);
    assert!(s.disposed());
    s.schedule(0, 100);
    assert_eq!(s.deadline(), None);
    assert!(!s.refresh(ON, || permission(1)).menu_changed);
}

fn menu_of(s: &Screen) -> TermMenu {
    parse_term_menu(&s.lines, None).unwrap()
}

#[test]
fn click_single_highlights_then_double_confirms() {
    let shown = menu_of(&permission(1));
    let item = shown.items[2].clone();
    let out = plan_click(&shown, Some(&shown), &item, 1, None, 1000);
    let ClickOutcome::Highlight { keys, predicted } = out else {
        panic!("{out:?}")
    };
    assert_eq!(keys, "\x1b[B\x1b[B");
    assert_eq!(predicted.index, 2);
    let again = plan_click(
        &shown,
        Some(&shown),
        &shown.items[1],
        1,
        Some(&predicted),
        1200,
    );
    let ClickOutcome::Highlight { keys, .. } = again else {
        panic!("{again:?}")
    };
    assert_eq!(keys, "\x1b[A");
    let stale = Predicted {
        at: 0,
        ..predicted.clone()
    };
    let late = plan_click(&shown, Some(&shown), &shown.items[1], 1, Some(&stale), 1000);
    let ClickOutcome::Highlight { keys, .. } = late else {
        panic!("{late:?}")
    };
    assert_eq!(keys, "\x1b[B");
    let confirm = plan_click(&shown, Some(&shown), &item, 2, None, 1000);
    assert_eq!(
        confirm,
        ClickOutcome::Confirm {
            keys: Some("3".into())
        }
    );
}

#[test]
fn click_stale_layout_and_missing_menu() {
    let shown = menu_of(&permission(1));
    let other = menu_of(&screen(
        &["Q?", "❯ 1. Yes", "  2. No", "Esc to cancel"],
        true,
    ));
    assert_eq!(
        plan_click(&shown, Some(&other), &shown.items[0], 1, None, 0),
        ClickOutcome::Stale
    );
    assert_eq!(
        plan_click(&shown, None, &shown.items[0], 1, None, 0),
        ClickOutcome::Stale
    );
}

#[test]
fn click_multi_and_other_pick_once() {
    let lines = [
        "Pick fruits?",
        "❯ 1. [ ] Apple",
        "  2. [ ] Banana",
        "  3. [ ] Type something",
        "  Submit",
        "Enter to select · Tab/Arrow keys to navigate · Esc to cancel",
    ];
    let shown = menu_of(&screen(&lines, true));
    let item = shown.items[1].clone();
    assert_eq!(
        plan_click(&shown, Some(&shown), &item, 1, None, 0),
        ClickOutcome::Pick { item: 1 }
    );
    assert_eq!(
        plan_click(&shown, Some(&shown), &item, 2, None, 0),
        ClickOutcome::Ignore
    );
}
