use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;

struct Size(usize, usize);
impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.1
    }
    fn screen_lines(&self) -> usize {
        self.1
    }
    fn columns(&self) -> usize {
        self.0
    }
}

struct Nop;
impl EventListener for Nop {
    fn send_event(&self, _: Event) {}
}

fn main() {
    let path = std::env::args().nth(1).expect("path");
    let data = std::fs::read(path).expect("read");
    let size = Size(80, 24);
    let mut term = Term::new(Config::default(), &size, Nop);
    let mut p: Processor = Processor::new();
    p.advance(&mut term, &data);
    let mut rows = Vec::new();
    for l in 0..24i32 {
        let mut s = String::new();
        for c in 0..80usize {
            let cell = &term.grid()[Point::new(Line(l), Column(c))];
            if cell.flags.contains(alacritty_terminal::term::cell::Flags::WIDE_CHAR_SPACER) {
                continue;
            }
            s.push(if cell.c == '\t' { ' ' } else { cell.c });
        }
        rows.push(s.trim_end().to_string());
    }
    print!("{}", rows.join("\n"));
}
