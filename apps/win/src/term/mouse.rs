use super::select;
use super::view::TerminalView;
use alacritty_terminal::term::TermMode;
use gpui::{Bounds, Context, DispatchPhase, Entity, Modifiers, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Window};

const RELEASE: u8 = 3;
const DRAG: u8 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Down,
    Up,
    Move,
}

pub fn mod_bits(m: &Modifiers) -> u8 {
    8 * u8::from(m.alt) + 16 * u8::from(m.control)
}

pub fn mouse_bytes(mode: TermMode, press: Press, held: bool, mods: u8, col: u16, row: u16) -> Option<Vec<u8>> {
    if !mode.intersects(TermMode::MOUSE_MODE) {
        return None;
    }
    let sgr = mode.contains(TermMode::SGR_MOUSE);
    let code = match press {
        Press::Down => 0,
        Press::Up if sgr => 0,
        Press::Up => RELEASE,
        Press::Move if held && mode.intersects(TermMode::MOUSE_DRAG | TermMode::MOUSE_MOTION) => DRAG,
        Press::Move if !held && mode.contains(TermMode::MOUSE_MOTION) => DRAG + RELEASE,
        Press::Move => return None,
    } + mods;
    if sgr {
        let end = if press == Press::Up { 'm' } else { 'M' };
        return Some(format!("\x1b[<{code};{};{}{end}", col + 1, row + 1).into_bytes());
    }
    let at = |v: u16| u8::try_from(v + 33).ok();
    Some(vec![0x1b, b'[', b'M', 32 + code, at(col)?, at(row)?])
}

pub fn report_allowed(press: Press, held: bool, mode: TermMode, display_offset: usize) -> bool {
    let fresh = press == Press::Down || (press == Press::Move && !held);
    !fresh || mode.contains(TermMode::ALT_SCREEN) || display_offset == 0
}

pub fn watch_drag(window: &mut Window, view: Entity<TerminalView>, bounds: Bounds<Pixels>) {
    window.on_mouse_event(move |ev: &MouseMoveEvent, phase, _, cx| {
        if phase != DispatchPhase::Bubble || !ev.dragging() || bounds.contains(&ev.position) {
            return;
        }
        view.update(cx, |v, cx| {
            if v.selecting || v.reporting {
                v.mouse_move(ev, cx);
            }
        });
    });
}

impl TerminalView {
    fn report(&mut self, press: Press, held: bool, mods: &Modifiers, pos: Point<Pixels>) -> bool {
        let (Some(s), Some(c)) = (self.session.clone(), self.cell_of(pos)) else { return false };
        if !s.is_live() {
            return false;
        }
        let mode = self.mode();
        let offset = s.model().term().grid().display_offset();
        if !report_allowed(press, held, mode, offset) {
            return false;
        }
        let Some(bytes) = mouse_bytes(mode, press, held, mod_bits(mods), c.col, c.row) else { return false };
        self.mouse_cell = Some((c.col, c.row));
        s.write(&bytes);
        true
    }

    pub(super) fn report_down(&mut self, ev: &MouseDownEvent, cx: &mut Context<Self>) -> bool {
        if ev.modifiers.shift || !self.report(Press::Down, true, &ev.modifiers, ev.position) {
            return false;
        }
        self.reporting = true;
        if let Some(s) = self.session.clone() {
            select::clear(&mut s.model());
        }
        cx.notify();
        true
    }

    pub(super) fn report_move(&mut self, ev: &MouseMoveEvent) -> bool {
        if self.reporting && !ev.dragging() {
            self.reporting = false;
            self.report(Press::Up, false, &ev.modifiers, ev.position);
        }
        let at = self.cell_of(ev.position).map(|c| (c.col, c.row));
        if at != self.mouse_cell && (self.reporting || !ev.modifiers.shift) {
            self.report(Press::Move, self.reporting, &ev.modifiers, ev.position);
        }
        self.reporting
    }

    pub(super) fn report_up(&mut self, ev: &MouseUpEvent) -> bool {
        if !std::mem::take(&mut self.reporting) {
            return false;
        }
        self.report(Press::Up, false, &ev.modifiers, ev.position);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SGR: TermMode = TermMode::MOUSE_REPORT_CLICK.union(TermMode::SGR_MOUSE);

    #[test]
    fn clicks_reach_programs_that_ask_for_the_mouse() {
        assert_eq!(mouse_bytes(TermMode::NONE, Press::Down, true, 0, 0, 0), None);
        assert_eq!(mouse_bytes(SGR, Press::Down, true, 0, 4, 9).as_deref(), Some(&b"\x1b[<0;5;10M"[..]));
        assert_eq!(mouse_bytes(SGR, Press::Up, false, 16, 4, 9).as_deref(), Some(&b"\x1b[<16;5;10m"[..]));
        assert_eq!(mouse_bytes(TermMode::MOUSE_REPORT_CLICK, Press::Down, true, 0, 0, 0).as_deref(), Some(&b"\x1b[M !!"[..]));
        assert_eq!(mouse_bytes(TermMode::MOUSE_REPORT_CLICK, Press::Up, false, 0, 1, 2).as_deref(), Some(&b"\x1b[M#\"#"[..]));
        assert_eq!(mouse_bytes(TermMode::MOUSE_REPORT_CLICK, Press::Down, true, 0, 400, 0), None);
    }

    #[test]
    fn moves_are_sent_only_in_drag_or_motion_mode() {
        assert_eq!(mouse_bytes(SGR, Press::Move, true, 0, 1, 1), None);
        assert_eq!(mouse_bytes(SGR | TermMode::MOUSE_DRAG, Press::Move, true, 0, 1, 1).as_deref(), Some(&b"\x1b[<32;2;2M"[..]));
        assert_eq!(mouse_bytes(SGR | TermMode::MOUSE_DRAG, Press::Move, false, 0, 1, 1), None);
        assert_eq!(mouse_bytes(SGR | TermMode::MOUSE_MOTION, Press::Move, false, 0, 1, 1).as_deref(), Some(&b"\x1b[<35;2;2M"[..]));
        assert_eq!(mod_bits(&Modifiers { alt: true, control: true, ..Default::default() }), 24);
    }

    #[test]
    fn no_new_reports_while_reading_history() {
        assert!(report_allowed(Press::Down, true, SGR, 0));
        assert!(!report_allowed(Press::Down, true, SGR, 5));
        assert!(!report_allowed(Press::Move, false, SGR, 5));
        assert!(report_allowed(Press::Move, true, SGR, 5));
        assert!(report_allowed(Press::Up, false, SGR, 5));
        assert!(report_allowed(Press::Down, true, SGR | TermMode::ALT_SCREEN, 5));
    }
}
