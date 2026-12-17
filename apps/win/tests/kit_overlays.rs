use gpui::{AnyElement, Context, FocusHandle, Focusable, IntoElement, Render, TestAppContext, Window, div, prelude::*};
use orrery_win::ui::icons::Icon;
use orrery_win::ui::kit::{
    Banner, BannerKind, BannerModel, Button, Dialog, DialogSize, Empty, EmptyKind, ItemKind, Menu, MenuEntry, MenuEvent, Popover, SideSheet, ToastHost, ToastKind, ToastQueue, ToastSpec, Tooltip,
};
use orrery_win::ui::theme::{Theme, ThemeId};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Dialog,
    Sheet,
    Popover,
    Banner,
    Empty,
    Toasts,
}

struct Overlays {
    mode: Mode,
    open: bool,
    busy: bool,
    size: DialogSize,
    frame: FocusHandle,
    stops: Vec<FocusHandle>,
    bare: bool,
    closes: Rc<Cell<u32>>,
    returned: Rc<RefCell<Vec<Option<String>>>>,
    banner: BannerModel,
    queue: ToastQueue,
    actions: Rc<RefCell<Vec<String>>>,
}

impl Render for Overlays {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity();
        let closes = self.closes.clone();
        let bare = self.bare;
        let body = div().flex().gap_2().children(self.stops.iter().enumerate().map(|(i, f)| {
            if bare { div().id(("bare", i)).track_focus(f).size_4().into_any_element() } else { Button::new(format!("b{i}"), "B").focus(f.clone()).into_any_element() }
        }));
        let layer: Option<AnyElement> = match (self.mode, self.open) {
            (Mode::Dialog, true) => Some(
                Dialog::new("quit", Icon::Info, "Thoát", body, div())
                    .size(self.size)
                    .busy(self.busy)
                    .focus(self.frame.clone(), self.stops.clone())
                    .on_close(move |_, cx| {
                        closes.set(closes.get() + 1);
                        me.update(cx, |o, cx| {
                            o.open = false;
                            cx.notify();
                        })
                    })
                    .into_any_element(),
            ),
            (Mode::Sheet, true) => Some(
                SideSheet::new("detail", "Chi tiết", body)
                    .busy(self.busy)
                    .focus(self.frame.clone(), self.stops.clone())
                    .on_close(move |_, cx| {
                        closes.set(closes.get() + 1);
                        me.update(cx, |o, cx| {
                            o.open = false;
                            cx.notify();
                        })
                    })
                    .into_any_element(),
            ),
            (Mode::Popover, true) => {
                let sink = self.returned.clone();
                Some(
                    div()
                        .relative()
                        .child(
                            Popover::new("info", body)
                                .return_to("anchor")
                                .focus(self.frame.clone())
                                .on_dismiss(move |t, _, cx| {
                                    sink.borrow_mut().push(t);
                                    me.update(cx, |o, cx| {
                                        o.open = false;
                                        cx.notify();
                                    })
                                }),
                        )
                        .into_any_element(),
                )
            }
            (Mode::Banner, _) => {
                let m = self.banner;
                self.banner.visible().then(|| {
                    Banner::new("net", m, "Mất kết nối")
                        .action("Thử lại", move |_, _| closes.set(closes.get() + 10))
                        .on_dismiss(move |_, cx| {
                            me.update(cx, |o, cx| {
                                o.banner.dismiss();
                                cx.notify();
                            })
                        })
                        .into_any_element()
                })
            }
            (Mode::Empty, _) => Some(Empty::new("none", EmptyKind::Error, "Lỗi tải").body("Thử lại sau").retry("Thử lại", move |_, _| closes.set(closes.get() + 1)).into_any_element()),
            (Mode::Toasts, _) => {
                let log = self.actions.clone();
                let log2 = self.actions.clone();
                Some(
                    ToastHost::new(&self.queue)
                        .on_action(move |id, _, _| log.borrow_mut().push(format!("act:{id}")))
                        .on_dismiss(move |id, _, _| log2.borrow_mut().push(format!("x:{id}")))
                        .into_any_element(),
                )
            }
            _ => None,
        };
        div().size_full().relative().children(layer)
    }
}

fn overlays(mode: Mode, cx: &mut TestAppContext) -> (gpui::Entity<Overlays>, &mut gpui::VisualTestContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::Galaxy)));
    let (view, vcx) = cx.add_window_view(|window, cx| {
        let stops: Vec<FocusHandle> = (0..3).map(|_| cx.focus_handle()).collect();
        window.focus(&stops[0], cx);
        Overlays {
            mode,
            open: true,
            busy: false,
            size: DialogSize::Md,
            frame: cx.focus_handle(),
            stops,
            bare: false,
            closes: Rc::new(Cell::new(0)),
            returned: Rc::new(RefCell::new(Vec::new())),
            banner: BannerModel::new(BannerKind::Warning, true),
            queue: ToastQueue::default(),
            actions: Rc::new(RefCell::new(Vec::new())),
        }
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn focused(v: &gpui::Entity<Overlays>, cx: &mut gpui::VisualTestContext) -> Vec<bool> {
    let stops = v.read_with(cx, |o, _| o.stops.clone());
    cx.update(|window, _| stops.iter().map(|s| s.is_focused(window)).collect())
}

#[gpui::test]
fn dialog_escape_closes_once(cx: &mut TestAppContext) {
    let (v, cx) = overlays(Mode::Dialog, cx);
    cx.simulate_keystrokes("escape");
    assert_eq!(v.read_with(cx, |o, _| (o.closes.get(), o.open)), (1, false));
}

#[gpui::test]
fn dialog_busy_blocks_escape(cx: &mut TestAppContext) {
    let (v, cx) = overlays(Mode::Dialog, cx);
    v.update(cx, |o, cx| {
        o.busy = true;
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    assert_eq!(v.read_with(cx, |o, _| (o.closes.get(), o.open)), (0, true));
}

#[gpui::test]
fn dialog_tab_traps_focus_at_both_edges(cx: &mut TestAppContext) {
    let (v, cx) = overlays(Mode::Dialog, cx);
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(focused(&v, cx), vec![false, false, true]);
    cx.simulate_keystrokes("tab");
    assert_eq!(focused(&v, cx), vec![true, false, false]);
}

#[gpui::test]
fn dialog_tab_walks_every_stop_when_the_stops_are_not_tab_stops(cx: &mut TestAppContext) {
    let (v, cx) = overlays(Mode::Dialog, cx);
    v.update(cx, |o, cx| {
        o.bare = true;
        o.stops.push(cx.focus_handle());
        cx.notify();
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        let first = v.read(cx).stops[0].clone();
        window.focus(&first, cx);
    });
    cx.simulate_keystrokes("tab");
    assert_eq!(focused(&v, cx), vec![false, true, false, false]);
    cx.simulate_keystrokes("tab");
    assert_eq!(focused(&v, cx), vec![false, false, true, false]);
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(focused(&v, cx), vec![false, true, false, false]);
}

#[gpui::test]
fn dialog_renders_all_five_sizes(cx: &mut TestAppContext) {
    let (v, cx) = overlays(Mode::Dialog, cx);
    for size in DialogSize::ALL {
        v.update(cx, |o, cx| {
            o.size = size;
            cx.notify();
        });
        cx.run_until_parked();
    }
}

#[gpui::test]
fn sheet_escape_closes_and_busy_blocks(cx: &mut TestAppContext) {
    let (v, cx) = overlays(Mode::Sheet, cx);
    v.update(cx, |o, cx| {
        o.busy = true;
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    assert_eq!(v.read_with(cx, |o, _| o.closes.get()), 0);
    v.update(cx, |o, cx| {
        o.busy = false;
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    assert_eq!(v.read_with(cx, |o, _| (o.closes.get(), o.open)), (1, false));
}

#[gpui::test]
fn popover_escape_returns_focus_target(cx: &mut TestAppContext) {
    let (v, cx) = overlays(Mode::Popover, cx);
    cx.update(|window, cx| {
        let f = v.read(cx).frame.clone();
        window.focus(&f, cx);
    });
    cx.simulate_keystrokes("escape");
    assert_eq!(v.read_with(cx, |o, _| o.returned.borrow().clone()), vec![Some("anchor".to_owned())]);
    assert!(!v.read_with(cx, |o, _| o.open));
}

#[gpui::test]
fn banner_dismiss_hides_and_error_is_alert(cx: &mut TestAppContext) {
    let (v, cx) = overlays(Mode::Banner, cx);
    assert!(v.read_with(cx, |o, _| o.banner.visible()));
    v.update(cx, |o, cx| {
        o.banner.dismiss();
        cx.notify();
    });
    cx.run_until_parked();
    assert!(!v.read_with(cx, |o, _| o.banner.visible()));
    assert_eq!(BannerKind::Error.role(), "alert");
}

#[gpui::test]
fn empty_error_with_retry_renders(cx: &mut TestAppContext) {
    let (v, cx) = overlays(Mode::Empty, cx);
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |o, _| o.closes.get()), 0);
}

#[gpui::test]
fn toast_host_renders_max_three_and_queue_evicts(cx: &mut TestAppContext) {
    let (v, cx) = overlays(Mode::Toasts, cx);
    v.update(cx, |o, cx| {
        for (n, id) in ["a", "b", "c", "d"].iter().enumerate() {
            o.queue.push(ToastSpec::new(id, ToastKind::Success, *id).action("undo", "Hoàn tác"), n as u64);
        }
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |o, _| o.queue.visible()), 3);
    let act = v.update(cx, |o, _| o.queue.act("d", 10));
    assert_eq!(act.as_deref(), Some("undo"));
}

#[gpui::test]
fn menu_keys_emit_activation_and_close(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::Galaxy)));
    let (menu, cx) = cx.add_window_view(|window, cx| {
        let m = Menu::new(
            "ctx",
            vec![
                MenuEntry::item("copy", "Copy").with_keys("Ctrl+C"),
                MenuEntry::item("off", "Off").disabled(),
                MenuEntry::item("wrap", "Wrap").with_kind(ItemKind::Check(false)),
                MenuEntry::sub("more", "More", vec![MenuEntry::item("deep", "Deep")]),
            ],
            cx,
        );
        window.focus(&m.focus_handle(cx), cx);
        m
    });
    cx.run_until_parked();
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    cx.update(|_, cx| {
        cx.subscribe(&menu, move |_, ev: &MenuEvent, _| {
            sink.borrow_mut().push(match ev {
                MenuEvent::Activated(id) => format!("act:{id}"),
                MenuEvent::Closed => "closed".to_owned(),
            })
        })
        .detach()
    });
    cx.simulate_keystrokes("down enter");
    cx.simulate_keystrokes("down right enter");
    cx.simulate_keystrokes("left escape");
    assert_eq!(log.borrow().clone(), vec!["act:wrap".to_owned(), "act:deep".to_owned(), "closed".to_owned()]);
    assert_eq!(menu.read_with(cx, |m, _| m.model().depth()), 0);
}

#[gpui::test]
fn tooltip_view_shows_text_and_shortcut(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::Galaxy)));
    let (tip, cx) = cx.add_window_view(|_, _| Tooltip::new("Mở palette", Some("Ctrl+K".into())));
    cx.run_until_parked();
    assert_eq!(tip.read_with(cx, |t, _| t.description()), "Mở palette (Ctrl+K)");
}
