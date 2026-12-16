use host_core::facade::tray_state::{self, Tips, TrayState};
use host_core::facade::tray_waiting::{self, Row, Waiting};
use ui_base::i18n::{host_t_for, Args, Locale, Platform};

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TrayStateDto {
    Idle,
    Running,
    Needs,
    Error,
}

impl From<TrayState> for TrayStateDto {
    fn from(s: TrayState) -> Self {
        match s {
            TrayState::Idle => TrayStateDto::Idle,
            TrayState::Running => TrayStateDto::Running,
            TrayState::Needs => TrayStateDto::Needs,
            TrayState::Error => TrayStateDto::Error,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TrayWaitingRowDto {
    pub id: String,
    pub menu_id: String,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TrayStateSummaryDto {
    pub state: TrayStateDto,
    pub waiting: u32,
    pub running: u32,
    pub errors: u32,
    pub tooltip: String,
    pub header: String,
    pub rows: Vec<TrayWaitingRowDto>,
}

fn locale_of(raw: &str) -> Locale {
    Locale::parse(raw).unwrap_or(Locale::Vi)
}

fn template(locale: Locale, key: &str) -> String {
    host_t_for(locale, Platform::Mac, key, &Args::new().set("n", "{n}"))
}

fn tooltip_for(locale: Locale, waiting: usize, running: usize, errors: usize) -> String {
    let (w, r, e) = (template(locale, "host.tray.tooltip"), template(locale, "host.tray.tip.running"), template(locale, "host.tray.tip.error"));
    tray_state::tooltip(&Tips { waiting: &w, running: &r, error: &e }, waiting, running, errors)
}

fn clamp(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn summarize(locale: Locale, w: &Waiting) -> TrayStateSummaryDto {
    let header = tray_waiting::header(&template(locale, "host.tray.waiting"), w.total);
    let rows = w
        .rows
        .iter()
        .map(|row| {
            let label = tray_waiting::row_label(row);
            TrayWaitingRowDto { id: row.id.clone(), menu_id: tray_waiting::item_id(row), label: if label.is_empty() { row.id.clone() } else { label } }
        })
        .collect();
    TrayStateSummaryDto {
        state: tray_state::resolve(w.total, w.running, w.errors).into(),
        waiting: clamp(w.total),
        running: clamp(w.running),
        errors: clamp(w.errors),
        tooltip: tooltip_for(locale, w.total, w.running, w.errors),
        header,
        rows,
    }
}

#[uniffi::export]
pub fn tray_resolve(waiting: u32, running: u32, errors: u32) -> TrayStateDto {
    tray_state::resolve(waiting as usize, running as usize, errors as usize).into()
}

#[uniffi::export]
pub fn tray_tooltip(locale: String, waiting: u32, running: u32, errors: u32) -> String {
    tooltip_for(locale_of(&locale), waiting as usize, running as usize, errors as usize)
}

#[uniffi::export]
pub fn tray_row_label(agent: String, project: String, question: String) -> String {
    let field = |s: &str, max: usize| tray_waiting::clip(s, max);
    tray_waiting::row_label(&Row { id: String::new(), agent: field(&agent, 30), project: field(&project, 30), question: field(&question, tray_waiting::MAX_TEXT) })
}

#[uniffi::export]
pub fn tray_state(locale: String, waiting_json: String) -> TrayStateSummaryDto {
    let raw = serde_json::from_str(&waiting_json).unwrap_or(serde_json::Value::Null);
    summarize(locale_of(&locale), &tray_waiting::parse(&raw))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(locale: &str, raw: serde_json::Value) -> TrayStateSummaryDto {
        tray_state(locale.into(), raw.to_string())
    }

    #[test]
    fn empty_is_idle_with_bare_tooltip_and_no_rows() {
        let s = run("en", json!({}));
        assert_eq!((s.state, s.waiting, s.running, s.errors), (TrayStateDto::Idle, 0, 0, 0));
        assert_eq!(s.tooltip, "Orrery");
        assert!(s.rows.is_empty());
        assert_eq!(tray_state("en".into(), "not json".into()), s);
    }

    #[test]
    fn waiting_rows_match_host_core_labels_and_menu_ids() {
        let raw = json!({"total": 3, "running": 1, "rows": [
            {"id": "t1", "agent": "claude", "project": "orrery", "question": "Allow  edit?"},
            {"id": "t2", "agent": "codex", "project": "", "question": ""},
            {"id": "t3", "agent": "", "project": "", "question": ""}
        ]});
        let s = run("en", raw.clone());
        let w = tray_waiting::parse(&raw);
        assert_eq!(s.state, TrayStateDto::Needs);
        assert_eq!((s.waiting, s.running, s.errors), (3, 1, 0));
        assert_eq!(s.header, "Waiting for you (3)");
        assert_eq!(s.rows.len(), 3);
        for (dto, row) in s.rows.iter().zip(&w.rows) {
            assert_eq!(dto.id, row.id);
            assert_eq!(dto.menu_id, tray_waiting::item_id(row));
        }
        assert_eq!(s.rows[0].label, "claude - orrery: Allow edit?");
        assert_eq!(s.rows[1].label, "codex");
        assert_eq!(s.rows[2].label, "t3");
    }

    #[test]
    fn errors_win_over_waiting_and_running() {
        let s = run("en", json!({"total": 2, "running": 3, "errors": 1, "rows": [{"id": "a"}]}));
        assert_eq!(s.state, TrayStateDto::Error);
        assert_eq!(s.tooltip, "Orrery - 1 error, 2 waiting for you, 3 running");
    }

    #[test]
    fn running_only_and_resolve_priority() {
        assert_eq!(run("en", json!({"running": 2})).state, TrayStateDto::Running);
        assert_eq!(tray_resolve(0, 0, 0), TrayStateDto::Idle);
        assert_eq!(tray_resolve(0, 1, 0), TrayStateDto::Running);
        assert_eq!(tray_resolve(1, 1, 0), TrayStateDto::Needs);
        assert_eq!(tray_resolve(1, 1, 1), TrayStateDto::Error);
    }

    #[test]
    fn locale_changes_text_and_unknown_falls_back_to_vi() {
        let raw = json!({"total": 1, "rows": [{"id": "a", "agent": "x"}]});
        let en = run("en", raw.clone());
        let vi = run("vi", raw.clone());
        assert_ne!(en.header, vi.header);
        assert_ne!(en.tooltip, vi.tooltip);
        assert_eq!(run("zz", raw), vi);
        assert_eq!(tray_tooltip("en".into(), 2, 3, 0), "Orrery - 2 waiting for you, 3 running");
        assert_eq!(tray_tooltip("vi".into(), 2, 3, 0), vi_tooltip(2, 3, 0));
    }

    fn vi_tooltip(w: usize, r: usize, e: usize) -> String {
        tooltip_for(Locale::Vi, w, r, e)
    }

    #[test]
    fn row_label_clips_like_host_core() {
        let long = "q".repeat(100);
        let label = tray_row_label("claude".into(), "p".into(), long.clone());
        let expect = tray_waiting::row_label(&Row { id: String::new(), agent: "claude".into(), project: "p".into(), question: tray_waiting::clip(&long, tray_waiting::MAX_TEXT) });
        assert_eq!(label, expect);
        assert!(label.ends_with('…'));
        assert_eq!(tray_row_label(String::new(), String::new(), String::new()), "");
    }
}
