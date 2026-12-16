use std::time::{Duration, Instant};

use host_core::tray_state::{MIN_GAP, Tips, TrayState, Variant, resolve, size_for, tooltip};
use host_core::tray_waiting::{self, Waiting};
use ui_base::i18n::{Args, Locale, Platform, host_t_for};

use super::tray_menu::{ID_COMPACT, ID_LOGIN, ID_LOGS, ID_OPEN, ID_QUIT, ID_WAIT_HEAD, IconState, IconTheme, MenuItemModel, TrayIcon, TrayView};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labels {
    pub waiting_header: String,
    pub open: String,
    pub compact: String,
    pub login: String,
    pub logs: String,
    pub quit: String,
    pub tip_waiting: String,
    pub tip_running: String,
    pub tip_error: String,
}

fn text(locale: Locale, key: &str) -> String {
    host_t_for(locale, Platform::Win, key, &Args::new())
}

fn template(locale: Locale, key: &str) -> String {
    host_t_for(locale, Platform::Win, key, &Args::new().set("n", "{n}"))
}

impl Labels {
    pub fn for_locale(locale: Locale) -> Labels {
        Labels {
            waiting_header: template(locale, "host.tray.waiting"),
            open: text(locale, "host.tray.open"),
            compact: text(locale, "host.tray.compact"),
            login: text(locale, "host.tray.login"),
            logs: text(locale, "host.tray.logs"),
            quit: text(locale, "host.tray.quit"),
            tip_waiting: template(locale, "host.tray.tooltip"),
            tip_running: template(locale, "host.tray.tip.running"),
            tip_error: template(locale, "host.tray.tip.error"),
        }
    }
}

pub fn menu_items(waiting: &Waiting, labels: &Labels, login_supported: bool, login_on: bool) -> Vec<MenuItemModel> {
    let mut out = Vec::new();
    let rows = tray_waiting::entries(waiting, &labels.waiting_header);
    if !rows.is_empty() {
        for (i, e) in rows.into_iter().enumerate() {
            if i == 0 {
                out.push(MenuItemModel::Header { id: ID_WAIT_HEAD.into(), label: e.label });
            } else {
                out.push(MenuItemModel::Entry { id: e.id, label: e.label, enabled: e.enabled });
            }
        }
        out.push(MenuItemModel::Separator);
    }
    out.push(MenuItemModel::Entry { id: ID_OPEN.into(), label: labels.open.clone(), enabled: true });
    out.push(MenuItemModel::Entry { id: ID_COMPACT.into(), label: labels.compact.clone(), enabled: true });
    out.push(MenuItemModel::Separator);
    out.push(MenuItemModel::Check { id: ID_LOGIN.into(), label: labels.login.clone(), enabled: login_supported, checked: login_on });
    out.push(MenuItemModel::Entry { id: ID_LOGS.into(), label: labels.logs.clone(), enabled: true });
    out.push(MenuItemModel::Separator);
    out.push(MenuItemModel::Entry { id: ID_QUIT.into(), label: labels.quit.clone(), enabled: true });
    out
}

fn state_of(s: TrayState) -> IconState {
    match s {
        TrayState::Idle => IconState::Idle,
        TrayState::Running => IconState::Running,
        TrayState::Needs => IconState::Needs,
        TrayState::Error => IconState::Error,
    }
}

fn theme_of(v: Variant) -> IconTheme {
    match v {
        Variant::Light => IconTheme::Light,
        Variant::Dark => IconTheme::Dark,
        Variant::Mid => IconTheme::Mid,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Poll {
    Skip,
    Apply(TrayView),
    Wait(Duration),
}

pub struct TrayModel {
    waiting: Waiting,
    labels: Labels,
    login: Option<bool>,
    variant: Variant,
    size: u32,
    applied: Option<TrayView>,
    last: Option<Instant>,
    pending: bool,
}

impl TrayModel {
    pub fn new(labels: Labels, variant: Variant, scale: f64) -> TrayModel {
        TrayModel { waiting: Waiting::default(), labels, login: None, variant, size: size_for(scale), applied: None, last: None, pending: false }
    }

    pub fn set_waiting(&mut self, waiting: Waiting) {
        self.waiting = waiting;
    }

    pub fn set_labels(&mut self, labels: Labels) {
        self.labels = labels;
    }

    pub fn set_login(&mut self, login: Option<bool>) {
        self.login = login;
    }

    pub fn set_env(&mut self, variant: Variant, scale: f64) {
        self.variant = variant;
        self.size = size_for(scale);
    }

    pub fn view(&self) -> TrayView {
        let w = &self.waiting;
        let tips = Tips { waiting: &self.labels.tip_waiting, running: &self.labels.tip_running, error: &self.labels.tip_error };
        TrayView {
            items: menu_items(w, &self.labels, self.login.is_some(), self.login == Some(true)),
            icon: TrayIcon { state: state_of(resolve(w.total, w.running, w.errors)), theme: theme_of(self.variant), size: self.size },
            tooltip: tooltip(&tips, w.total, w.running, w.errors),
        }
    }

    pub fn poll(&mut self, now: Instant) -> Poll {
        let want = self.view();
        if self.applied.as_ref() == Some(&want) {
            self.pending = false;
            return Poll::Skip;
        }
        if let Some(last) = self.last {
            let elapsed = now.saturating_duration_since(last);
            if elapsed < MIN_GAP {
                if self.pending {
                    return Poll::Skip;
                }
                self.pending = true;
                return Poll::Wait(MIN_GAP - elapsed);
            }
        }
        self.applied = Some(want.clone());
        self.last = Some(now);
        self.pending = false;
        Poll::Apply(want)
    }

    pub fn release(&mut self) {
        self.pending = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use host_core::tray_waiting::{MAX_ROWS, Row};

    fn model() -> TrayModel {
        TrayModel::new(Labels::for_locale(Locale::En), Variant::Dark, 1.0)
    }

    fn waiting(total: usize, running: usize, errors: usize) -> Waiting {
        let rows = (0..total.min(8)).map(|i| Row { id: format!("t{i}"), agent: "claude".into(), project: "p".into(), question: "ok?".into() }).collect();
        Waiting { total, running, errors, rows }
    }

    fn en() -> Labels {
        Labels::for_locale(Locale::En)
    }

    fn find<'a>(items: &'a [MenuItemModel], id: &str) -> &'a MenuItemModel {
        items
            .iter()
            .find(|i| match i {
                MenuItemModel::Header { id: x, .. } | MenuItemModel::Entry { id: x, .. } | MenuItemModel::Check { id: x, .. } => x == id,
                MenuItemModel::Separator => false,
            })
            .unwrap()
    }

    fn apply(m: &mut TrayModel, now: Instant) -> TrayView {
        match m.poll(now) {
            Poll::Apply(v) => v,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn icon_has_four_states_with_error_over_needs_over_running() {
        let mut m = model();
        assert_eq!(m.view().icon.state, IconState::Idle);
        m.set_waiting(waiting(0, 2, 0));
        assert_eq!(m.view().icon.state, IconState::Running);
        m.set_waiting(waiting(1, 2, 0));
        assert_eq!(m.view().icon.state, IconState::Needs);
        m.set_waiting(waiting(1, 2, 1));
        assert_eq!(m.view().icon.state, IconState::Error);
    }

    #[test]
    fn menu_grows_with_the_waiting_count() {
        let mut m = model();
        let base = m.view().items.len();
        m.set_waiting(waiting(3, 0, 0));
        assert_eq!(m.view().items.len(), base + 1 + 3 + 1);
        m.set_waiting(waiting(0, 0, 0));
        assert_eq!(m.view().items.len(), base);
    }

    #[test]
    fn tooltip_and_login_follow_the_state() {
        let mut m = model();
        assert_eq!(m.view().tooltip, "Orrery");
        m.set_waiting(waiting(2, 1, 0));
        assert_eq!(m.view().tooltip, "Orrery - 2 waiting for you, 1 running");
        assert!(m.view().items.iter().any(|i| matches!(i, MenuItemModel::Check { enabled: false, .. })));
        m.set_login(Some(true));
        assert!(m.view().items.iter().any(|i| matches!(i, MenuItemModel::Check { enabled: true, checked: true, .. })));
    }

    #[test]
    fn locale_change_relabels_the_menu() {
        let mut m = model();
        m.set_labels(Labels::for_locale(Locale::Vi));
        assert!(m.view().items.iter().any(|i| matches!(i, MenuItemModel::Entry { label, .. } if label == "Cửa sổ gọn")));
    }

    #[test]
    fn display_scale_picks_the_icon_size() {
        let mut m = model();
        assert_eq!(m.view().icon.size, 16);
        m.set_env(Variant::Light, 1.5);
        assert_eq!((m.view().icon.size, m.view().icon.theme), (24, IconTheme::Light));
    }

    #[test]
    fn first_poll_applies_and_an_identical_one_is_skipped() {
        let mut m = model();
        let t0 = Instant::now();
        apply(&mut m, t0);
        assert_eq!(m.poll(t0 + Duration::from_secs(9)), Poll::Skip);
    }

    #[test]
    fn a_change_inside_one_second_waits_once_then_applies_the_latest() {
        let mut m = model();
        let t0 = Instant::now();
        apply(&mut m, t0);
        m.set_waiting(waiting(1, 0, 0));
        assert_eq!(m.poll(t0 + Duration::from_millis(300)), Poll::Wait(Duration::from_millis(700)));
        m.set_waiting(waiting(2, 0, 0));
        assert_eq!(m.poll(t0 + Duration::from_millis(400)), Poll::Skip);
        m.release();
        let v = apply(&mut m, t0 + MIN_GAP);
        assert_eq!(v.tooltip, "Orrery - 2 waiting for you");
    }

    #[test]
    fn a_change_after_the_gap_applies_right_away() {
        let mut m = model();
        let t0 = Instant::now();
        apply(&mut m, t0);
        m.set_waiting(waiting(0, 0, 1));
        assert_eq!(apply(&mut m, t0 + Duration::from_millis(1500)).icon.state, IconState::Error);
    }

    #[test]
    fn a_timer_that_fires_early_waits_again() {
        let mut m = model();
        let t0 = Instant::now();
        apply(&mut m, t0);
        m.set_waiting(waiting(1, 0, 0));
        m.poll(t0 + Duration::from_millis(100));
        m.release();
        assert_eq!(m.poll(t0 + Duration::from_millis(990)), Poll::Wait(Duration::from_millis(10)));
    }

    #[test]
    fn at_most_one_apply_per_second_under_a_burst() {
        let mut m = model();
        let t0 = Instant::now();
        let mut applies = 0;
        for i in 0..50u64 {
            m.set_waiting(waiting((i % 5) as usize, 0, 0));
            let now = t0 + Duration::from_millis(i * 20);
            match m.poll(now) {
                Poll::Apply(_) => applies += 1,
                Poll::Wait(_) => {
                    m.release();
                }
                Poll::Skip => {}
            }
        }
        assert_eq!(applies, 1);
    }

    #[test]
    fn a_menu_only_change_is_gated_too() {
        let mut m = model();
        let t0 = Instant::now();
        apply(&mut m, t0);
        m.set_login(Some(false));
        assert!(matches!(m.poll(t0 + Duration::from_millis(10)), Poll::Wait(_)));
    }

    #[test]
    fn no_waiting_means_only_the_fixed_items() {
        let items = menu_items(&Waiting::default(), &en(), true, false);
        assert_eq!(items.len(), 7);
        assert!(matches!(&items[0], MenuItemModel::Entry { id, .. } if id == ID_OPEN));
        assert_eq!(items.iter().filter(|i| **i == MenuItemModel::Separator).count(), 2);
    }

    #[test]
    fn waiting_rows_follow_the_count_and_stop_at_max_rows() {
        let one = menu_items(&waiting(1, 0, 0), &en(), true, false);
        assert_eq!(one.len(), 1 + 1 + 1 + 7);
        assert!(matches!(&one[0], MenuItemModel::Header { label, .. } if label == "Waiting for you (1)"));
        let many = menu_items(&waiting(11, 0, 0), &en(), true, false);
        assert_eq!(many.len(), 1 + MAX_ROWS + 1 + 7);
        assert!(matches!(&many[0], MenuItemModel::Header { label, .. } if label == "Waiting for you (11)"));
        assert!(matches!(&many[1], MenuItemModel::Entry { label, .. } if label == "claude - p: ok?"));
    }

    #[test]
    fn labels_come_from_the_catalog_in_en_and_vi() {
        let en = en();
        assert_eq!(
            (en.open.as_str(), en.compact.as_str(), en.login.as_str(), en.logs.as_str(), en.quit.as_str()),
            ("Open dashboard", "Compact window", "Start with Windows", "Open log folder", "Quit")
        );
        let vi = Labels::for_locale(Locale::Vi);
        assert_eq!((vi.open.as_str(), vi.compact.as_str(), vi.login.as_str(), vi.quit.as_str()), ("Mở dashboard", "Cửa sổ gọn", "Chạy cùng Windows", "Thoát"));
        assert_eq!(vi.waiting_header, "Chờ chủ nhân ({n})");
        let items = menu_items(&waiting(2, 0, 0), &vi, true, false);
        assert!(matches!(&items[0], MenuItemModel::Header { label, .. } if label == "Chờ chủ nhân (2)"));
        assert_eq!(find(&items, ID_COMPACT), &MenuItemModel::Entry { id: ID_COMPACT.into(), label: "Cửa sổ gọn".into(), enabled: true });
    }

    #[test]
    fn built_menu_entries_map_to_events() {
        use crate::os::OsEvent;
        use crate::os::tray_menu::event_of;
        let items = menu_items(&waiting(2, 0, 0), &en(), true, false);
        assert_eq!(event_of(find(&items, ID_COMPACT)), Some(OsEvent::OpenCompact));
        assert_eq!(event_of(find(&items, "wait:t1")), Some(OsEvent::OpenSession { machine: String::new(), id: "t1".into() }));
        assert_eq!(event_of(find(&items, ID_WAIT_HEAD)), None);
        assert_eq!(event_of(find(&items, ID_LOGIN)), Some(OsEvent::SetLogin(true)));
        let off = menu_items(&Waiting::default(), &en(), false, false);
        assert_eq!(event_of(find(&off, ID_LOGIN)), None);
    }
}
