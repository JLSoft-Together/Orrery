use super::tree::TreeRow;

const BASE: f64 = 4.0;
const LEAD: f64 = 14.0 + 4.0;
const ICON: f64 = 16.0 + 4.0;
const TAIL: f64 = 28.0;

pub fn row_content_width(row: &TreeRow, indent: f64, measure: &dyn Fn(&str, bool) -> f64, extra: Option<&dyn Fn(&TreeRow) -> f64>) -> f64 {
    let left = BASE + (row.depth as f64 - 1.0).max(0.0) * indent;
    let icon = if row.depth > 0 { ICON } else { 0.0 };
    let text = measure(&row.name, row.depth == 0);
    (left + LEAD + icon + text + TAIL + extra.map_or(0.0, |e| e(row))).ceil()
}

pub fn tree_content_width(rows: &[TreeRow], indent: f64, measure: &dyn Fn(&str, bool) -> f64, extra: Option<&dyn Fn(&TreeRow) -> f64>) -> f64 {
    let mut widest = 0.0;
    for row in rows {
        if row.depth == 0 {
            continue;
        }
        let w = row_content_width(row, indent, measure, extra);
        if w > widest {
            widest = w;
        }
    }
    widest
}
