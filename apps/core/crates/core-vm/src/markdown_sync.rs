use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct SourceAnchor {
    pub line: f64,
    pub top: f64,
}

fn clamp(v: f64, max: f64) -> f64 {
    v.max(0.0).min(max)
}

pub fn preview_scroll_for(anchors: &[SourceAnchor], top_line: f64, total_lines: f64, scroll_height: f64, client_height: f64) -> f64 {
    let max = (scroll_height - client_height).max(0.0);
    if max == 0.0 {
        return 0.0;
    }
    let total = total_lines.max(1.0);
    if anchors.is_empty() {
        return clamp(((top_line - 1.0) / total) * max, max);
    }
    let mut prev = SourceAnchor { line: 1.0, top: 0.0 };
    let mut next = SourceAnchor { line: total + 1.0, top: scroll_height };
    for a in anchors {
        if a.line <= top_line {
            prev = *a;
        } else {
            next = *a;
            break;
        }
    }
    let span = next.line - prev.line;
    let at = if span > 0.0 { prev.top + ((top_line - prev.line) / span) * (next.top - prev.top) } else { prev.top };
    clamp(at, max)
}
