use super::marks::PaneMarks;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit;
use crate::ui::tokens::Space;
use crate::vm::status::Status;
use gpui::{App, Div, div, prelude::*};

const COMMAND_MAX: usize = 40;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StripPart {
    Running,
    Last { ok: bool, command: String, code: i64, time: String },
}

pub fn elapsed_label(ms: u64) -> String {
    match ms {
        0..=999 => format!("{ms}ms"),
        1_000..=59_999 => format!("{:.1}s", ms as f64 / 1000.0),
        60_000..=3_599_999 => format!("{}m {}s", ms / 60_000, (ms % 60_000) / 1000),
        _ => format!("{}h {}m", ms / 3_600_000, (ms % 3_600_000) / 60_000),
    }
}

pub fn command_label(raw: &str) -> String {
    let line = raw.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
    if line.chars().count() <= COMMAND_MAX {
        return line.to_owned();
    }
    let cut: String = line.chars().take(COMMAND_MAX - 1).collect();
    format!("{cut}…")
}

pub fn parts(m: &PaneMarks) -> Vec<StripPart> {
    let mut out = Vec::new();
    if m.running.is_some() {
        out.push(StripPart::Running);
    }
    if let Some(l) = &m.last {
        out.push(StripPart::Last { ok: l.exit_code == 0, command: command_label(&l.command), code: l.exit_code, time: elapsed_label(l.elapsed_ms) });
    }
    out
}

pub fn strip(marks: &PaneMarks, cx: &App) -> Option<Div> {
    let parts = parts(marks);
    if parts.is_empty() {
        return None;
    }
    let mut row = div().flex().items_center().gap(Space::LG);
    for p in parts {
        row = row.child(match p {
            StripPart::Running => kit::status_label(Status::Working, t(cx, "term.marks.running"), cx),
            StripPart::Last { ok: true, command, time, .. } => kit::status_label(Status::Done, t_args(cx, "term.marks.ok", &[("command", command), ("time", time)]), cx),
            StripPart::Last { ok: false, command, code, time } => {
                kit::status_label(Status::Error, t_args(cx, "term.marks.failed", &[("command", command), ("code", code.to_string()), ("time", time)]), cx)
            }
        });
    }
    Some(row)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::term::marks::CmdMark;

    fn mark(cmd: &str, code: i64, ms: u64) -> CmdMark {
        CmdMark { command: cmd.into(), exit_code: code, elapsed_ms: ms }
    }

    #[test]
    fn elapsed_steps() {
        assert_eq!(elapsed_label(40), "40ms");
        assert_eq!(elapsed_label(1500), "1.5s");
        assert_eq!(elapsed_label(125_000), "2m 5s");
        assert_eq!(elapsed_label(7_260_000), "2h 1m");
    }

    #[test]
    fn command_takes_the_first_line_and_truncates() {
        assert_eq!(command_label("\n  ls -la\nmore"), "ls -la");
        let long = "x".repeat(60);
        let c = command_label(&long);
        assert_eq!(c.chars().count(), COMMAND_MAX);
        assert!(c.ends_with('…'));
        assert_eq!(command_label(""), "");
    }

    #[test]
    fn nothing_known_shows_nothing_and_failures_carry_the_exit_code() {
        assert!(parts(&PaneMarks::default()).is_empty());
        let mut m = PaneMarks::default();
        m.running(Some(4));
        assert_eq!(parts(&m), [StripPart::Running]);
        m.finished([mark("cargo test", 101, 2000)]);
        assert_eq!(parts(&m)[1], StripPart::Last { ok: false, command: "cargo test".into(), code: 101, time: "2.0s".into() });
        m.finished([mark("true", 0, 5)]);
        assert!(matches!(&parts(&m)[1], StripPart::Last { ok: true, .. }));
    }
}
