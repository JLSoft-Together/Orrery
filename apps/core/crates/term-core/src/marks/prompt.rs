use super::redact::{redact_line, utf16_len};
use super::OUTPUT_PROMPT_MAX;

pub fn elapsed_text(ms: u64) -> String {
    if ms < 1000 {
        return format!("{ms}ms");
    }
    let mut s = ms / 1000;
    let h = s / 3600;
    s -= h * 3600;
    let m = s / 60;
    s -= m * 60;
    if h > 0 {
        return format!("{h}h {m:02}m");
    }
    if m > 0 {
        return format!("{m}m {s:02}s");
    }
    format!("{s}s")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PromptFacts<'a> {
    pub command: &'a str,
    pub exit_code: Option<i64>,
    pub elapsed_ms: Option<u64>,
}

pub fn output_prompt(cmd: PromptFacts<'_>, output: &str, place: &str) -> String {
    let code = cmd.exit_code.map_or_else(|| "?".to_owned(), |c| c.to_string());
    let mut facts = vec![format!("exit {code}")];
    if let Some(ms) = cmd.elapsed_ms {
        facts.push(elapsed_text(ms));
    }
    let place = if place.is_empty() { String::new() } else { format!(" in {place}") };
    let head = format!("Output of `{}` ({}){place}:", redact_line(cmd.command, 300), facts.join(", "));
    let normalized = output.replace("\r\n", "\n").replace('\r', "\n");
    let budget = OUTPUT_PROMPT_MAX as i64 - utf16_len(&head) as i64 - 10;
    let mut kept: Vec<String> = Vec::new();
    let mut cut = false;
    let mut size: i64 = 0;
    let mut tail = true;
    for raw in normalized.rsplit('\n') {
        let line = redact_line(raw, 300);
        if tail && line.is_empty() {
            continue;
        }
        tail = false;
        let add = utf16_len(&line) as i64 + 1;
        if size + add > budget {
            cut = true;
            break;
        }
        kept.push(line);
        size += add;
    }
    let mut out = Vec::with_capacity(kept.len() + 4);
    out.push(head.as_str());
    out.push("```");
    if cut {
        out.push("…");
    }
    out.extend(kept.iter().rev().map(String::as_str));
    out.push("```");
    out.join("\n")
}
