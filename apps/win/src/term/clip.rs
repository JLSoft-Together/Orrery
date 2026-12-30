use super::input::paste_bytes;
use super::select;
use super::view::{LinkKind, TerminalView};
use crate::vm::launch::LaunchAgent;
use crate::vm::pasted::PastedItem;
use alacritty_terminal::grid::Scroll;
use alacritty_terminal::term::TermMode;
use gpui::{App, ClipboardEntry, ClipboardItem, Context, Keystroke, MouseDownEvent, ScrollEvent, Window};

pub const NEWLINE: &[u8] = b"\n";
const WHEEL_MAX: i32 = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipKey {
    Newline,
    Copy,
    Paste,
}

pub fn clip_key(ks: &Keystroke, mac: bool) -> Option<ClipKey> {
    let m = ks.modifiers;
    if m.alt || m.platform || m.function {
        return None;
    }
    match ks.key.as_str() {
        "enter" if m.shift != m.control => Some(ClipKey::Newline),
        "c" if m.control && !mac => Some(ClipKey::Copy),
        "v" if m.control && !mac => Some(ClipKey::Paste),
        "insert" if m.control && !m.shift && !mac => Some(ClipKey::Copy),
        "insert" if m.shift && !m.control => Some(ClipKey::Paste),
        _ => None,
    }
}

pub fn image_key(agent: Option<LaunchAgent>, windows: bool) -> Option<&'static [u8]> {
    match agent? {
        LaunchAgent::Claude if windows => Some(b"\x1bv"),
        LaunchAgent::Claude | LaunchAgent::Codex => Some(b"\x16"),
        LaunchAgent::Shell => None,
    }
}

pub fn wheel_bytes(mode: TermMode, lines: i32, col: u16, row: u16) -> Option<Vec<u8>> {
    let n = lines.unsigned_abs().min(WHEEL_MAX as u32) as usize;
    let up = lines > 0;
    if mode.intersects(TermMode::MOUSE_MODE) {
        let button = if up { 64 } else { 65 };
        let one = if mode.contains(TermMode::SGR_MOUSE) {
            format!("\x1b[<{button};{};{}M", col + 1, row + 1).into_bytes()
        } else {
            let at = |v: u16| u8::try_from(v + 33).unwrap_or(u8::MAX);
            vec![0x1b, b'[', b'M', button + 32, at(col), at(row)]
        };
        return Some(one.repeat(n));
    }
    if !mode.contains(TermMode::ALT_SCREEN) {
        return None;
    }
    let lead = if mode.contains(TermMode::APP_CURSOR) { "\x1bO" } else { "\x1b[" };
    Some(format!("{lead}{}", if up { 'A' } else { 'B' }).into_bytes().repeat(n))
}

fn clipboard_paths(item: &ClipboardItem) -> Vec<String> {
    item.entries()
        .iter()
        .filter_map(|e| match e {
            ClipboardEntry::ExternalPaths(p) => Some(p.paths().iter().map(|p| p.to_string_lossy().into_owned())),
            _ => None,
        })
        .flatten()
        .collect()
}

fn paths_text(paths: &[String]) -> Option<String> {
    let quoted: Vec<String> = paths.iter().map(|p| super::drop_paths::quote_path(p)).collect();
    (!quoted.is_empty()).then(|| format!("{} ", quoted.join(" ")))
}

impl TerminalView {
    pub fn set_agent_probe(&mut self, probe: impl Fn(Option<u32>, &App) -> Option<LaunchAgent> + 'static) {
        self.agent = Some(std::rc::Rc::new(probe));
    }

    pub fn agent(&self, cx: &App) -> Option<LaunchAgent> {
        self.agent.as_ref().and_then(|f| f(self.shell_pid(), cx)).filter(|a| *a != LaunchAgent::Shell)
    }

    pub fn program_takes_paste(&self) -> bool {
        self.bracketed_paste() && self.session.as_ref().is_some_and(|s| s.marks().lock().running.is_some())
    }

    pub(super) fn on_clip_key(&mut self, ks: &Keystroke, cx: &mut Context<Self>) -> bool {
        match clip_key(ks, cfg!(target_os = "macos")) {
            Some(ClipKey::Newline) if self.agent(cx).is_some() || self.program_takes_paste() => {
                self.commit_preedit(cx);
                self.send(NEWLINE, cx);
                true
            }
            Some(ClipKey::Copy) => {
                let done = self.copy(cx).is_some();
                if done && let Some(s) = self.session.clone() {
                    select::clear(&mut s.model());
                    cx.notify();
                }
                done
            }
            Some(ClipKey::Paste) => {
                self.commit_preedit(cx);
                self.paste(cx);
                true
            }
            _ => false,
        }
    }

    pub(super) fn paste(&mut self, cx: &mut Context<Self>) {
        let Some(item) = cx.read_from_clipboard() else { return };
        let paths = clipboard_paths(&item);
        let agent = self.agent(cx).or_else(|| self.program_takes_paste().then_some(LaunchAgent::Claude));
        let text = paths_text(&paths).or_else(|| item.text()).filter(|t| !t.is_empty());
        if let Some(text) = text {
            let bracketed = self.mode().contains(TermMode::BRACKETED_PASTE);
            self.send(&paste_bytes(&text, bracketed), cx);
            if agent.is_some() && !paths.is_empty() {
                cx.emit(super::view::TermEvent::Pasted(PastedItem::Files(paths)));
            }
        } else if let Some(img) = item.entries().iter().find_map(|e| if let ClipboardEntry::Image(i) = e { Some(i.clone()) } else { None })
            && let Some(key) = image_key(agent, cfg!(windows))
        {
            self.send(key, cx);
            cx.emit(super::view::TermEvent::Pasted(PastedItem::Image(img)));
        }
    }

    pub(super) fn right_click(&mut self, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        let Some(link) = self.link_under(ev.position) else { return };
        let text = match link.kind {
            LinkKind::Url(url) => url,
            LinkKind::File { path, .. } => path,
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        cx.emit(super::view::TermEvent::LinkCopied);
        cx.stop_propagation();
    }

    pub(super) fn take_clipboard(&mut self, texts: Vec<String>, cx: &mut Context<Self>) {
        if let Some(text) = texts.into_iter().rfind(|t| !t.is_empty())
            && self.focused_now()
        {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    pub(super) fn on_scroll(&mut self, ev: &ScrollEvent, cx: &mut Context<Self>) {
        let Some(s) = self.session.clone() else { return };
        let ch = self.paint.borrow().cell_h;
        self.scroll_rem += f32::from(ev.delta.pixel_delta(ch).y) / f32::from(ch);
        let lines = self.scroll_rem.trunc() as i32;
        if lines == 0 {
            return;
        }
        self.scroll_rem -= lines as f32;
        let at = self.cell_of(ev.position);
        if let Some(bytes) = at.and_then(|c| wheel_bytes(self.mode(), lines, c.col, c.row)) {
            s.write(&bytes);
            return;
        }
        s.model().term_mut().scroll_display(Scroll::Delta(lines));
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ks(s: &'static str) -> Keystroke {
        Keystroke::parse(s).expect("keystroke")
    }

    #[test]
    fn enter_with_one_modifier_is_a_newline() {
        assert_eq!(clip_key(&ks("shift-enter"), false), Some(ClipKey::Newline));
        assert_eq!(clip_key(&ks("ctrl-enter"), false), Some(ClipKey::Newline));
        for other in ["enter", "alt-enter", "ctrl-shift-enter", "ctrl-alt-v", "v"] {
            assert_eq!(clip_key(&ks(other), false), None, "{other}");
        }
        assert_eq!(clip_key(&ks("ctrl-c"), false), Some(ClipKey::Copy));
        assert_eq!(clip_key(&ks("ctrl-v"), false), Some(ClipKey::Paste));
        assert_eq!(clip_key(&ks("ctrl-v"), true), None);
        assert_eq!(clip_key(&ks("ctrl-insert"), false), Some(ClipKey::Copy));
        assert_eq!(clip_key(&ks("shift-insert"), false), Some(ClipKey::Paste));
        assert_eq!(clip_key(&ks("insert"), false), None);
    }

    #[test]
    fn each_agent_gets_its_own_image_key() {
        assert_eq!(image_key(Some(LaunchAgent::Claude), true), Some(&b"\x1bv"[..]));
        assert_eq!(image_key(Some(LaunchAgent::Claude), false), Some(&b"\x16"[..]));
        assert_eq!(image_key(Some(LaunchAgent::Codex), true), Some(&b"\x16"[..]));
        assert_eq!(image_key(None, true), None);
    }

    #[test]
    fn the_wheel_reaches_full_screen_programs_only() {
        assert_eq!(wheel_bytes(TermMode::NONE, 3, 0, 0), None);
        assert_eq!(wheel_bytes(TermMode::ALT_SCREEN, 2, 0, 0).as_deref(), Some(&b"\x1b[A\x1b[A"[..]));
        assert_eq!(wheel_bytes(TermMode::ALT_SCREEN | TermMode::APP_CURSOR, -1, 0, 0).as_deref(), Some(&b"\x1bOB"[..]));
        assert_eq!(wheel_bytes(TermMode::MOUSE_REPORT_CLICK | TermMode::SGR_MOUSE, -1, 4, 9).as_deref(), Some(&b"\x1b[<65;5;10M"[..]));
        assert_eq!(wheel_bytes(TermMode::MOUSE_REPORT_CLICK, 1, 0, 0).as_deref(), Some(&b"\x1b[M\x60!!"[..]));
    }
}
