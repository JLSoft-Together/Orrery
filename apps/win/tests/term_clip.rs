use std::sync::{Arc, Mutex};

use gpui::{ClipboardItem, Entity, Focusable, Image, ImageFormat, Modifiers, MouseButton, MouseDownEvent, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, point};
use orrery_win::app::keymap;
use orrery_win::term::{PaneHost, PaneOpen, RemotePty, TermFeed, TerminalView};
use orrery_win::ui::theme::{Theme, ThemeId};
use orrery_win::vm::launch::LaunchAgent;

#[derive(Clone, Default)]
struct Pty(Arc<Mutex<Vec<u8>>>);

impl RemotePty for Pty {
    fn input(&self, data: &[u8]) -> bool {
        self.0.lock().expect("lock").extend_from_slice(data);
        true
    }
    fn resize(&self, _: u16, _: u16) {}
    fn close(&self) {}
}

#[derive(Default)]
struct Host {
    pty: Pty,
    feed: Mutex<Option<TermFeed>>,
}

impl PaneHost for Host {
    fn owner(&self, _: &[u32]) -> Option<String> {
        None
    }
    fn open(&self, _: &PaneOpen, _: u16, _: u16, feed: TermFeed) -> Result<Box<dyn RemotePty>, String> {
        *self.feed.lock().expect("lock") = Some(feed);
        Ok(Box::new(self.pty.clone()))
    }
}

struct Stage<'a> {
    host: Arc<Host>,
    view: Entity<TerminalView>,
    cx: &'a mut VisualTestContext,
}

fn stage<'a>(agent: Option<LaunchAgent>, screen: &str, cx: &'a mut TestAppContext) -> Stage<'a> {
    cx.update(|cx| {
        cx.set_global(Theme::load(ThemeId::NeutralDark));
        orrery_win::ui::i18n::set_locale(ui_base::i18n::Locale::En, cx);
        keymap::install(cx);
    });
    let host = Arc::new(Host::default());
    let h = host.clone();
    let (view, cx) = cx.add_window_view(move |_, cx| {
        let mut v = TerminalView::hub_shell(None, h, cx);
        v.set_agent_probe(move |_, _| agent);
        v
    });
    cx.run_until_parked();
    let s = Stage { host, view, cx };
    s.feed(screen);
    s.cx.run_until_parked();
    let focus = s.view.read_with(s.cx, |v, cx| v.focus_handle(cx));
    s.cx.update(|window, cx| {
        window.activate_window();
        window.focus(&focus, cx);
    });
    s.cx.run_until_parked();
    s
}

impl Stage<'_> {
    fn feed(&self, text: &str) {
        let feed = self.host.feed.lock().expect("lock");
        let feed = feed.as_ref().expect("open");
        feed.data(text.as_bytes());
        feed.wake();
    }

    fn typed(&mut self, keys: &str) -> Vec<u8> {
        self.host.pty.0.lock().expect("lock").clear();
        self.cx.simulate_keystrokes(keys);
        self.cx.run_until_parked();
        self.host.pty.0.lock().expect("lock").clone()
    }

    fn at(&self, col: f32) -> Point<Pixels> {
        let b = self.view.read_with(self.cx, |v, _| v.grid_bounds()).expect("grid");
        let (cols, rows) = self.view.read_with(self.cx, |v, _| {
            let s = v.session().expect("session").model();
            (f32::from(s.cols()), f32::from(s.rows()))
        });
        b.origin + point(b.size.width * (col / cols), b.size.height * (0.5 / rows))
    }

    fn clip(&mut self) -> Option<String> {
        self.cx.read_from_clipboard().and_then(|c| c.text())
    }

    fn select(&mut self, from: f32, to: f32) {
        let (a, b) = (self.at(from), self.at(to));
        self.cx.simulate_mouse_down(a, MouseButton::Left, Modifiers::default());
        self.cx.simulate_mouse_move(b, MouseButton::Left, Modifiers::default());
        self.cx.simulate_mouse_up(b, MouseButton::Left, Modifiers::default());
        self.cx.run_until_parked();
    }
}

#[gpui::test]
fn enter_with_shift_or_ctrl_adds_a_line_in_an_agent(cx: &mut TestAppContext) {
    let mut s = stage(Some(LaunchAgent::Claude), "> ", cx);
    assert_eq!(s.typed("shift-enter"), b"\n");
    assert_eq!(s.typed("ctrl-enter"), b"\n");
    assert_eq!(s.typed("enter"), b"\r");
}

#[gpui::test]
fn enter_with_shift_still_runs_in_a_plain_shell(cx: &mut TestAppContext) {
    let mut s = stage(None, "$ ", cx);
    assert_eq!(s.typed("shift-enter"), b"\r");
}

#[gpui::test]
fn ctrl_v_pastes_text_and_hands_images_to_the_agent(cx: &mut TestAppContext) {
    let mut s = stage(Some(LaunchAgent::Claude), "\x1b[?2004h> ", cx);
    s.cx.write_to_clipboard(ClipboardItem::new_string("a\nb".into()));
    assert_eq!(s.typed("ctrl-v"), b"\x1b[200~a\rb\x1b[201~");
    assert_eq!(s.typed("ctrl-shift-v"), b"\x1b[200~a\rb\x1b[201~");
    s.cx.write_to_clipboard(ClipboardItem::new_image(&Image::from_bytes(ImageFormat::Png, vec![1, 2, 3])));
    let want: &[u8] = if cfg!(windows) { b"\x1bv" } else { b"\x16" };
    assert_eq!(s.typed("ctrl-v"), want);
}

#[gpui::test]
fn ctrl_c_copies_a_selection_then_interrupts(cx: &mut TestAppContext) {
    let mut s = stage(Some(LaunchAgent::Claude), "hello world", cx);
    s.select(0.1, 4.9);
    assert_eq!(s.typed("ctrl-c"), b"");
    assert_eq!(s.clip().as_deref(), Some("hello"));
    assert_eq!(s.typed("ctrl-c"), b"\x03");
}

#[gpui::test]
fn a_right_click_on_a_link_copies_it(cx: &mut TestAppContext) {
    let mut s = stage(Some(LaunchAgent::Claude), "see https://example.com/a/b now", cx);
    s.cx.write_to_clipboard(ClipboardItem::new_string("old".into()));
    let off = s.at(1.5);
    s.cx.simulate_event(MouseDownEvent { button: MouseButton::Right, position: off, click_count: 1, ..Default::default() });
    assert_eq!(s.clip().as_deref(), Some("old"));
    let on = s.at(10.5);
    s.cx.simulate_event(MouseDownEvent { button: MouseButton::Right, position: on, click_count: 1, ..Default::default() });
    assert_eq!(s.clip().as_deref(), Some("https://example.com/a/b"));
}

#[gpui::test]
fn the_wheel_and_program_copy_work_on_a_full_screen_program(cx: &mut TestAppContext) {
    let mut s = stage(Some(LaunchAgent::Codex), "\x1b[?1049h\x1b[?1000h\x1b[?1006hhi", cx);
    s.typed("");
    let at = s.at(0.5);
    s.cx.simulate_event(ScrollEvent { position: at, delta: ScrollDelta::Lines(point(0.0, 1.0)), ..Default::default() });
    assert_eq!(s.host.pty.0.lock().expect("lock").as_slice(), b"\x1b[<64;1;1M");
    s.feed("\x1b]52;c;Y29waWVk\x07");
    s.cx.run_until_parked();
    assert_eq!(s.clip().as_deref(), Some("copied"));
}

#[gpui::test]
fn shift_enter_is_a_new_line_in_a_program_started_by_hand_but_not_at_the_shell_prompt(cx: &mut TestAppContext) {
    let s = stage(None, "\x1b[?2004h", cx);
    s.cx.simulate_keystrokes("shift-enter");
    s.cx.run_until_parked();
    assert_eq!(*s.host.pty.0.lock().expect("lock"), b"\r");
    s.host.pty.0.lock().expect("lock").clear();
    s.view.read_with(s.cx, |v, _| v.session().expect("session").marks().lock().running(Some(1)));
    s.cx.simulate_keystrokes("shift-enter ctrl-enter");
    s.cx.run_until_parked();
    assert_eq!(*s.host.pty.0.lock().expect("lock"), b"\n\n");
}
