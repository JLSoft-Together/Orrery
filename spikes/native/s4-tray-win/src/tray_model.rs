pub const MAX_ROWS: usize = 8;
pub const MAX_TEXT: usize = 60;
pub const WAIT_PREFIX: &str = "wait:";
pub const HEAD_ID: &str = "wait-head";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Row {
    pub id: String,
    pub agent: String,
    pub project: String,
    pub question: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Waiting {
    pub total: usize,
    pub running: usize,
    pub errors: usize,
    pub rows: Vec<Row>,
}

#[derive(Debug, Clone)]
pub struct Labels {
    pub waiting_header: String,
    pub open: String,
    pub compact: String,
    pub login: String,
    pub logs: String,
    pub quit: String,
}

impl Default for Labels {
    fn default() -> Self {
        Labels {
            waiting_header: "{n} waiting for you".into(),
            open: "Open Orrery".into(),
            compact: "Compact".into(),
            login: "Start with Windows".into(),
            logs: "Open log folder".into(),
            quit: "Quit".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItemModel {
    Header { id: String, label: String },
    Entry { id: String, label: String, enabled: bool },
    Check { id: String, label: String, enabled: bool, checked: bool },
    Separator,
}

pub fn clip(text: &str, max: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max {
        return flat;
    }
    let head: String = flat.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", head.trim_end())
}

pub fn row_label(row: &Row) -> String {
    let who = match (row.agent.is_empty(), row.project.is_empty()) {
        (false, false) => format!("{} - {}", row.agent, row.project),
        (false, true) => row.agent.clone(),
        (true, false) => row.project.clone(),
        (true, true) => String::new(),
    };
    match (who.is_empty(), row.question.is_empty()) {
        (_, true) => who,
        (true, false) => row.question.clone(),
        (false, false) => format!("{who}: {}", row.question),
    }
}

pub fn terminal_of(menu_id: &str) -> Option<&str> {
    menu_id.strip_prefix(WAIT_PREFIX).filter(|s| !s.is_empty())
}

pub fn menu_items(w: &Waiting, labels: &Labels, login_supported: bool, login_on: bool) -> Vec<MenuItemModel> {
    let mut out = Vec::new();
    if !w.rows.is_empty() {
        out.push(MenuItemModel::Header { id: HEAD_ID.into(), label: labels.waiting_header.replace("{n}", &w.total.to_string()) });
        for row in w.rows.iter().take(MAX_ROWS) {
            let label = clip(&row_label(row), MAX_TEXT);
            out.push(MenuItemModel::Entry {
                id: format!("{WAIT_PREFIX}{}", row.id),
                label: if label.is_empty() { row.id.clone() } else { label },
                enabled: true,
            });
        }
        out.push(MenuItemModel::Separator);
    }
    out.push(MenuItemModel::Entry { id: "open".into(), label: labels.open.clone(), enabled: true });
    out.push(MenuItemModel::Entry { id: "compact".into(), label: labels.compact.clone(), enabled: true });
    out.push(MenuItemModel::Separator);
    out.push(MenuItemModel::Check { id: "login".into(), label: labels.login.clone(), enabled: login_supported, checked: login_on });
    out.push(MenuItemModel::Entry { id: "logs".into(), label: labels.logs.clone(), enabled: true });
    out.push(MenuItemModel::Separator);
    out.push(MenuItemModel::Entry { id: "quit".into(), label: labels.quit.clone(), enabled: true });
    out
}

pub fn sample_waiting(n: usize, salt: usize) -> Waiting {
    let rows = (0..n.min(MAX_ROWS))
        .map(|i| Row { id: format!("t{i}"), agent: "Claude".into(), project: format!("alpha{}", (i + salt) % 7), question: "Run the test suite?".into() })
        .collect();
    Waiting { total: n, running: 1, errors: 0, rows }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(items: &[MenuItemModel], f: impl Fn(&MenuItemModel) -> bool) -> usize {
        items.iter().filter(|i| f(i)).count()
    }

    #[test]
    fn eight_waiting_rows_plus_five_fixed_items() {
        let items = menu_items(&sample_waiting(11, 0), &Labels::default(), true, false);
        let waiting = count(&items, |i| matches!(i, MenuItemModel::Entry { id, .. } if id.starts_with(WAIT_PREFIX)));
        let fixed = count(&items, |i| matches!(i, MenuItemModel::Entry { id, .. } if !id.starts_with(WAIT_PREFIX)) || matches!(i, MenuItemModel::Check { .. }));
        assert_eq!((waiting, fixed), (8, 5));
        assert_eq!(count(&items, |i| matches!(i, MenuItemModel::Separator)), 3);
        assert_eq!(items.len(), 1 + 8 + 1 + 2 + 1 + 2 + 1 + 1);
        assert!(matches!(&items[0], MenuItemModel::Header { label, .. } if label == "11 waiting for you"));
    }

    #[test]
    fn no_waiting_rows_means_no_header_and_no_lead_separator() {
        let items = menu_items(&Waiting::default(), &Labels::default(), true, false);
        assert!(matches!(&items[0], MenuItemModel::Entry { id, .. } if id == "open"));
        assert_eq!(count(&items, |i| matches!(i, MenuItemModel::Separator)), 2);
        assert_eq!(items.len(), 7);
    }

    #[test]
    fn login_is_disabled_when_unsupported_and_checked_when_on() {
        let items = menu_items(&Waiting::default(), &Labels::default(), false, true);
        assert!(items.contains(&MenuItemModel::Check { id: "login".into(), label: "Start with Windows".into(), enabled: false, checked: true }));
    }

    #[test]
    fn long_question_is_cut_to_sixty_chars_on_one_line() {
        let w = Waiting { total: 1, rows: vec![Row { id: "a".into(), question: format!("{}\nmore", "x".repeat(100)), ..Row::default() }], ..Waiting::default() };
        let items = menu_items(&w, &Labels::default(), true, false);
        let MenuItemModel::Entry { label, .. } = &items[1] else { panic!() };
        assert_eq!(label.chars().count(), MAX_TEXT);
        assert!(label.ends_with('…') && !label.contains('\n'));
    }

    #[test]
    fn row_label_joins_agent_project_question() {
        let r = Row { id: "a".into(), agent: "Claude".into(), project: "p".into(), question: "Go?".into() };
        assert_eq!(row_label(&r), "Claude - p: Go?");
        assert_eq!(row_label(&Row { id: "a".into(), ..Row::default() }), "");
    }

    #[test]
    fn empty_label_falls_back_to_the_row_id() {
        let w = Waiting { total: 1, rows: vec![Row { id: "zz".into(), ..Row::default() }], ..Waiting::default() };
        assert!(matches!(&menu_items(&w, &Labels::default(), true, false)[1], MenuItemModel::Entry { label, .. } if label == "zz"));
    }

    #[test]
    fn terminal_id_comes_back_from_the_menu_id() {
        assert_eq!(terminal_of("wait:t3"), Some("t3"));
        assert_eq!(terminal_of("wait:"), None);
        assert_eq!(terminal_of("open"), None);
    }

    #[test]
    fn ten_rebuilds_per_second_are_deterministic() {
        let a = menu_items(&sample_waiting(8, 3), &Labels::default(), true, false);
        let b = menu_items(&sample_waiting(8, 3), &Labels::default(), true, false);
        assert_eq!(a, b);
    }
}
