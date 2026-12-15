use crate::marks::{is_js_space, FinishedCommand};

pub const HISTORY_MAX: usize = 200;
pub const HISTORY_SHOWN_MAX: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CmdEntry {
    pub cmd: String,
    pub code: i64,
    pub ms: u64,
    pub at: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunMode {
    Fill,
    Run,
}

impl RunMode {
    pub fn as_str(self) -> &'static str {
        match self {
            RunMode::Fill => "fill",
            RunMode::Run => "run",
        }
    }
}

pub fn filter_history<'a>(items: &'a [CmdEntry], query: &str) -> Vec<&'a CmdEntry> {
    let lower = query.to_lowercase();
    let words: Vec<&str> = lower.split(is_js_space).filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return items.iter().take(HISTORY_SHOWN_MAX).collect();
    }
    items
        .iter()
        .filter(|e| {
            let text = e.cmd.to_lowercase();
            words.iter().all(|w| text.contains(w))
        })
        .collect()
}

pub fn move_selection(sel: i64, delta: i64, count: i64) -> i64 {
    if count <= 0 {
        return 0;
    }
    (sel + delta).rem_euclid(count)
}

pub fn is_multiline(cmd: &str) -> bool {
    cmd.contains(['\r', '\n'])
}

pub fn pick_mode(shift: bool, cmd: &str, at_prompt: bool) -> RunMode {
    if shift && !is_multiline(cmd) && at_prompt {
        RunMode::Run
    } else {
        RunMode::Fill
    }
}

pub fn paste_text(cmd: &str, bracketed: bool) -> String {
    if bracketed {
        return cmd.to_owned();
    }
    let mut parts: Vec<&str> = Vec::new();
    let mut rest = cmd;
    while let Some(i) = rest.find(['\r', '\n']) {
        let head = rest[..i].trim_end_matches(is_js_space);
        parts.push(head);
        rest = rest[i..].trim_start_matches(is_js_space);
    }
    parts.push(rest);
    parts.join(" ")
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FinishPlan {
    pub error_bookmark: Option<(i64, i64)>,
    pub history: Option<CmdEntry>,
}

pub fn finish_plan(done: &FinishedCommand, marks_on: bool, can_history: bool) -> FinishPlan {
    FinishPlan {
        error_bookmark: (done.exit_code != 0 && marks_on && done.line >= 0).then_some((done.line, done.exit_code)),
        history: (done.trusted && can_history).then(|| CmdEntry {
            cmd: done.command.clone(),
            code: done.exit_code,
            ms: done.elapsed_ms,
            at: done.ended_at,
        }),
    }
}

fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

fn local(ms: i64, offset_min: i32) -> (i64, u32, u32, i64, i64) {
    let t = ms.div_euclid(60_000) + i64::from(offset_min);
    let days = t.div_euclid(1440);
    let mins = t.rem_euclid(1440);
    let (y, m, d) = civil(days);
    (y, m, d, mins / 60, mins % 60)
}

pub fn clock_text(at: i64, now: i64, offset_min: i32) -> String {
    let (y, m, d, hh, mm) = local(at, offset_min);
    let (ny, nm, nd, _, _) = local(now, offset_min);
    let time = format!("{hh:02}:{mm:02}");
    if (y, m, d) == (ny, nm, nd) {
        time
    } else {
        format!("{d}/{m} {time}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paste_joins_lines_like_the_web_regex() {
        assert_eq!(paste_text("a  \r\n  b\n\nc", false), "a b c");
        assert_eq!(paste_text("a\nb", true), "a\nb");
        assert_eq!(paste_text("one", false), "one");
    }

    #[test]
    fn clock_uses_the_given_offset() {
        let at = 1_795_424_700_000;
        assert_eq!(clock_text(at, at, 0), "09:05");
        assert_eq!(clock_text(at, at, 420), "16:05");
        assert_eq!(clock_text(at, at + 86_400_000, -600), "22/11 23:05");
    }
}
