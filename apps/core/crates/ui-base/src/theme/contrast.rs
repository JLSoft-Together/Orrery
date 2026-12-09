use super::color::{contrast, over, parse_color, Rgb, BLACK};
use super::Tokens;

#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    pub fg: String,
    pub bg: String,
    pub ratio: f64,
    pub min: f64,
}

impl Check {
    pub fn passes(&self) -> bool {
        self.ratio >= self.min
    }
}

const TEXT: [&str; 11] = ["ink", "ink-muted", "ink-faint", "accent-ink", "working", "waiting", "idle", "done", "error", "diff-add", "diff-del"];
const GROUNDS: [&str; 4] = ["canvas", "side", "surface", "raised"];
const SOFT: [(&str, &str); 7] = [
    ("working", "working-soft"),
    ("waiting", "waiting-soft"),
    ("error", "error-soft"),
    ("done", "done-soft"),
    ("diff-add", "diff-add-soft"),
    ("diff-del", "diff-del-soft"),
    ("accent-ink", "accent-soft"),
];
const GLYPH: [&str; 4] = ["accent", "agent-claude", "agent-codex", "agent-shell-mark"];
const WELL_TEXT: [&str; 2] = ["well-ink", "well-dim"];
const WELL_ANSI: [u32; 12] = [1, 2, 3, 4, 5, 6, 9, 10, 11, 12, 13, 14];
const WELL_SYN: [&str; 7] = ["syn-keyword", "syn-string", "syn-number", "syn-comment", "syn-type", "syn-func", "syn-var"];

fn flat(t: &Tokens, key: &str, backdrop: Rgb) -> Option<Rgb> {
    let c = parse_color(t.get(key)?)?;
    Some(over(c.rgb, c.a, backdrop))
}

pub fn contrast_report(t: &Tokens) -> Vec<Check> {
    let mut rows = Vec::new();
    let Some(canvas) = flat(t, "canvas", BLACK) else {
        return rows;
    };
    let mut push = |fg: &str, bg: &str, a: Option<Rgb>, b: Option<Rgb>, min: f64| {
        let ratio = match (a, b) {
            (Some(a), Some(b)) => contrast(a, b),
            _ => 0.0,
        };
        rows.push(Check { fg: fg.into(), bg: bg.into(), ratio, min });
    };
    for g in GROUNDS {
        let ground = flat(t, g, canvas);
        for k in TEXT {
            let fg = ground.and_then(|gr| flat(t, k, gr));
            push(k, g, fg, ground, 4.5);
        }
    }
    let surface = flat(t, "surface", canvas);
    for (k, soft) in SOFT {
        let soft_bg = surface.and_then(|s| flat(t, soft, s));
        let fg = soft_bg.and_then(|b| flat(t, k, b));
        push(k, soft, fg, soft_bg, 4.5);
    }
    let accent = flat(t, "accent", canvas);
    push("on-accent", "accent", accent.and_then(|a| flat(t, "on-accent", a)), accent, 4.5);
    let control = flat(t, "control", canvas);
    push("ink", "control", control.and_then(|c| flat(t, "ink", c)), control, 4.5);
    for k in GLYPH {
        push(k, "surface", surface.and_then(|s| flat(t, k, s)), surface, 3.0);
    }
    let well = flat(t, "well", canvas);
    let mut well_keys: Vec<String> = WELL_TEXT.iter().map(|k| k.to_string()).collect();
    well_keys.extend(WELL_ANSI.iter().map(|i| format!("ansi-{i}")));
    well_keys.extend(WELL_SYN.iter().map(|k| k.to_string()));
    for k in well_keys {
        push(&k, "well", well.and_then(|w| flat(t, &k, w)), well, 4.5);
    }
    rows
}

pub fn failures(report: &[Check]) -> Vec<&Check> {
    report.iter().filter(|c| !c.passes()).collect()
}
