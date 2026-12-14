use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::term::Term;
use alacritty_terminal::vte::ansi::{Color, NamedColor};
use serde_json::{json, Value};

pub fn color_name(color: Color) -> String {
    match color {
        Color::Spec(rgb) => format!("#{:02x}{:02x}{:02x}", rgb.r, rgb.g, rgb.b),
        Color::Indexed(i) => format!("i{i}"),
        Color::Named(NamedColor::Foreground | NamedColor::Background) => "d".to_string(),
        Color::Named(n) => {
            let idx = n as usize;
            if idx < 16 {
                format!("i{idx}")
            } else {
                format!("n{idx}")
            }
        }
    }
}

pub fn flag_letters(flags: Flags) -> String {
    let table: [(Flags, char); 8] = [
        (Flags::BOLD, 'B'),
        (Flags::ITALIC, 'I'),
        (Flags::ALL_UNDERLINES, 'U'),
        (Flags::STRIKEOUT, 'S'),
        (Flags::INVERSE, 'R'),
        (Flags::HIDDEN, 'H'),
        (Flags::DIM, 'D'),
        (Flags::WIDE_CHAR, 'W'),
    ];
    table.iter().filter(|(f, _)| flags.intersects(*f)).map(|(_, c)| *c).collect()
}

struct Run {
    col: usize,
    text: String,
    fg: String,
    bg: String,
    flags: String,
}

impl Run {
    fn is_blank(&self) -> bool {
        self.fg == "d" && self.bg == "d" && self.flags.is_empty() && self.text.chars().all(|c| c == ' ')
    }

    fn to_json(&self) -> Value {
        json!({ "c": self.col, "t": self.text, "fg": self.fg, "bg": self.bg, "f": self.flags })
    }
}

fn runs(cells: impl Iterator<Item = (usize, Cell)>) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for (col, cell) in cells {
        if cell.flags.intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER) {
            continue;
        }
        let fg = color_name(cell.fg);
        let bg = color_name(cell.bg);
        let flags = flag_letters(cell.flags & !Flags::WIDE_CHAR);
        let mut text = String::new();
        text.push(if cell.c == '\t' { ' ' } else { cell.c });
        if let Some(extra) = cell.zerowidth() {
            text.extend(extra.iter());
        }
        let wide = cell.flags.contains(Flags::WIDE_CHAR);
        match out.last_mut() {
            Some(r) if r.fg == fg && r.bg == bg && r.flags == flags && !wide && !r.flags.contains('W') => r.text.push_str(&text),
            _ => out.push(Run { col, text, fg, bg, flags }),
        }
    }
    out
}

pub fn grid_json<L: EventListener>(term: &Term<L>) -> Value {
    let grid = term.grid();
    let rows: Vec<Value> = (0..term.screen_lines() as i32)
        .map(|l| {
            let row = &grid[Line(l)];
            let cells = (0..grid.columns()).map(|c| (c, row[Column(c)].clone()));
            let mut list = runs(cells);
            while list.last().is_some_and(Run::is_blank) {
                list.pop();
            }
            Value::Array(list.iter().filter(|r| !r.is_blank()).map(Run::to_json).collect())
        })
        .collect();
    let cursor = grid.cursor.point;
    json!({
        "cols": term.columns(),
        "rows": term.screen_lines(),
        "cursor": { "line": cursor.line.0, "col": cursor.column.0 },
        "grid": rows,
    })
}
