use core_vm::chart::{ChartSpec, Kind, Pad};
use core_vm::search::palette::PaletteMode;
use gpui::{AnyElement, Context, FocusHandle, IntoElement, Render, TestAppContext, UniformListScrollHandle, Window, div, prelude::*};
use orrery_win::ui::kit::{
    Accordion, AccordionModel, AccordionSection, Axis, CaptureModel, CaptureOutcome, Chart, ColorModel, ColorPicker, Command, CommandItem, CommandModel, Gauge, Heatmap, KeyCapture, KeyInput, ListModel, Markdown,
    Splitter, SplitterModel, Sparkline, StepItem, Stepper, StepperModel, TabItem, TabStrip, TabStripModel, TextInput, Tree, TreeModel, TreeNode, VirtualList, qr_named, reveal,
};
use orrery_win::ui::theme::{Theme, ThemeId};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

struct BigList {
    scroll: UniformListScrollHandle,
    model: ListModel,
    focus: FocusHandle,
    rendered: Rc<Cell<usize>>,
}

impl Render for BigList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity();
        let seen = self.rendered.clone();
        let row = Rc::new(move |ix: usize, _: bool, _: bool, _: &mut Window, _: &mut gpui::App| -> AnyElement {
            seen.set(seen.get() + 1);
            div().child(format!("row {ix}")).into_any_element()
        });
        let list = VirtualList::new("big", self.model.count, orrery_win::ui::tokens::Size::ROW, self.scroll.clone(), row)
            .state(self.model.active, Rc::new(self.model.selected.clone()))
            .focus(self.focus.clone())
            .on_key(move |k, _, cx| {
                me.update(cx, |h, cx| {
                    if h.model.key(k) {
                        if let Some(i) = h.model.active {
                            reveal(&h.scroll, i);
                        }
                        cx.notify();
                    }
                })
            });
        div().size_full().child(list)
    }
}

fn big(count: usize, cx: &mut TestAppContext) -> (gpui::Entity<BigList>, &mut gpui::VisualTestContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::Galaxy)));
    let (v, vcx) = cx.add_window_view(|window, cx| {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        BigList { scroll: UniformListScrollHandle::new(), model: ListModel::new(count, 32.0, 600.0), focus, rendered: Rc::new(Cell::new(0)) }
    });
    vcx.run_until_parked();
    (v, vcx)
}

#[gpui::test]
fn list_keys_move_active_row(cx: &mut TestAppContext) {
    let (v, cx) = big(50, cx);
    cx.simulate_keystrokes("down down down up");
    assert_eq!(v.read_with(cx, |h, _| h.model.active), Some(1));
    cx.simulate_keystrokes("end");
    assert_eq!(v.read_with(cx, |h, _| h.model.active), Some(49));
}

#[gpui::test]
fn list_of_100k_rows_only_builds_visible_rows_and_frames_stay_fast(cx: &mut TestAppContext) {
    let t0 = Instant::now();
    let (v, cx) = big(100_000, cx);
    let first = t0.elapsed();
    let first_rows = v.read_with(cx, |h, _| h.rendered.get());
    assert!(first_rows > 0 && first_rows < 200, "{first_rows}");
    let t1 = Instant::now();
    for _ in 0..20 {
        cx.simulate_keystrokes("pagedown");
    }
    let per_page = t1.elapsed() / 20;
    let t2 = Instant::now();
    cx.simulate_keystrokes("end");
    let jump = t2.elapsed();
    let total = v.read_with(cx, |h, _| h.rendered.get());
    println!("gpui list 100k rows: first frame {first:?}, {first_rows} rows built, pagedown+frame {per_page:?} avg, jump to end {jump:?}, rows built overall {total}");
    assert!(total < 5000, "{total}");
    assert_eq!(v.read_with(cx, |h, _| h.model.active), Some(99_999));
    assert!(per_page.as_millis() < 100, "{per_page:?}");
}

struct TreeHost {
    scroll: UniformListScrollHandle,
    model: Rc<TreeModel>,
    focus: FocusHandle,
}

impl Render for TreeHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity();
        let me2 = cx.entity();
        let tree = Tree::new("files", self.model.clone(), orrery_win::ui::tokens::Size::ROW, self.scroll.clone())
            .focus(self.focus.clone())
            .on_key(move |k, _, cx| {
                me.update(cx, |h, cx| {
                    Rc::make_mut(&mut h.model).key(k);
                    cx.notify();
                })
            })
            .on_pick(move |ix, _, cx| {
                me2.update(cx, |h, cx| {
                    Rc::make_mut(&mut h.model).pick(ix);
                    cx.notify();
                })
            });
        div().size_full().child(tree)
    }
}

#[gpui::test]
fn tree_arrow_keys_expand_and_collapse(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::Galaxy)));
    let nodes = vec![TreeNode::branch("a", "a", 0), TreeNode::leaf("a/x", "x", 1), TreeNode::leaf("a/y", "y", 1), TreeNode::branch("b", "b", 0)];
    let (v, cx) = cx.add_window_view(|window, cx| {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        TreeHost { scroll: UniformListScrollHandle::new(), model: Rc::new(TreeModel::new(nodes, 32.0, 300.0)), focus }
    });
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |h, _| h.model.len()), 2);
    cx.simulate_keystrokes("down right");
    assert_eq!(v.read_with(cx, |h, _| h.model.len()), 4);
    cx.simulate_keystrokes("right down left");
    assert_eq!(v.read_with(cx, |h, _| h.model.list.active), Some(0));
    cx.simulate_keystrokes("left");
    assert_eq!(v.read_with(cx, |h, _| h.model.len()), 2);
}

struct Misc {
    cmd: CommandModel,
    input: gpui::Entity<TextInput>,
    scroll: UniformListScrollHandle,
    frame: FocusHandle,
    tabs: TabStripModel,
    split: SplitterModel,
    capture: CaptureModel,
    color: ColorModel,
    accordion: AccordionModel,
    stepper: StepperModel,
    ran: Rc<Cell<u32>>,
    closed: Rc<Cell<u32>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Pane {
    Command,
    Tabs,
    Split,
    Capture,
    Accordion,
    Static,
}

struct MiscView {
    pane: Pane,
    m: Misc,
    split_focus: FocusHandle,
    acc_focus: FocusHandle,
}

impl Render for MiscView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity();
        let m = &self.m;
        let el: AnyElement = match self.pane {
            Pane::Command => {
                let (me_k, me_t, me_r, me_c) = (me.clone(), me.clone(), me.clone(), me.clone());
                let (ran, closed) = (m.ran.clone(), m.closed.clone());
                Command::new("palette", Rc::new(m.cmd.clone()), m.input.clone(), m.scroll.clone(), "no results")
                    .focus(m.frame.clone())
                    .on_key(move |k, _, cx| {
                        me_k.update(cx, |h, cx| {
                            h.m.cmd.key(k);
                            cx.notify();
                        })
                    })
                    .on_tab(move |back, _, cx| {
                        me_t.update(cx, |h, cx| {
                            h.m.cmd.cycle_scope(back);
                            cx.notify();
                        })
                    })
                    .on_run(move |_, cx| {
                        ran.set(ran.get() + 1);
                        me_r.update(cx, |_, cx| cx.notify())
                    })
                    .on_close(move |_, cx| {
                        closed.set(closed.get() + 1);
                        me_c.update(cx, |_, cx| cx.notify())
                    })
                    .into_any_element()
            }
            Pane::Tabs => TabStrip::new("ws", m.tabs.clone())
                .focus(m.frame.clone())
                .on_event(move |e, _, cx| {
                    me.update(cx, |h, cx| {
                        match e {
                            orrery_win::ui::kit::TabEvent::Select(i) => h.m.tabs.active = i,
                            orrery_win::ui::kit::TabEvent::Move { from, to } => {
                                h.m.tabs.move_tab(from, to);
                            }
                            orrery_win::ui::kit::TabEvent::Close(i) => {
                                h.m.tabs.close(i);
                            }
                        }
                        cx.notify();
                    })
                })
                .into_any_element(),
            Pane::Split => Splitter::new("main", m.split, div().child("a"), div().child("b"))
                .focus(self.split_focus.clone())
                .on_change(move |p, _, cx| {
                    me.update(cx, |h, cx| {
                        h.m.split.drag_to(p);
                        cx.notify();
                    })
                })
                .into_any_element(),
            Pane::Capture => KeyCapture::new("rebind", m.capture.clone(), "none", "press keys")
                .focus(m.frame.clone())
                .on_start(|_, _| {})
                .on_input({
                    let me = me.clone();
                    move |i: &KeyInput, _, cx| {
                        let i = KeyInput { key: i.key, ctrl: i.ctrl, alt: i.alt, shift: i.shift, platform: i.platform };
                        let key = i.key.to_owned();
                        let (ctrl, alt, shift, platform) = (i.ctrl, i.alt, i.shift, i.platform);
                        me.update(cx, |h, cx| {
                            let input = KeyInput { key: &key, ctrl, alt, shift, platform };
                            h.m.capture.feed(&input, &|_| None);
                            cx.notify();
                        })
                    }
                })
                .into_any_element(),
            Pane::Accordion => Accordion::new("faq", m.accordion.clone(), vec![AccordionSection { title: "one".into(), body: div().child("body one").into_any_element() }, AccordionSection { title: "two".into(), body: div().child("body two").into_any_element() }])
                .focus(self.acc_focus.clone())
                .on_toggle({
                    let me = me.clone();
                    move |i, _, cx| {
                        me.update(cx, |h, cx| {
                            h.m.accordion.toggle(i);
                            cx.notify();
                        })
                    }
                })
                .on_move(move |i, _, cx| {
                    me.update(cx, |h, cx| {
                        h.m.accordion.focus = i;
                        cx.notify();
                    })
                })
                .into_any_element(),
            Pane::Static => div()
                .flex()
                .flex_col()
                .child(ColorPicker::new("c", m.color.clone()))
                .child(Stepper::new("wiz", m.stepper.clone()))
                .child(Markdown::parse("md", "# T\n\n**b** `c` [l](https://a.dev)\n\n- x\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n```\ncode\n```"))
                .child(Sparkline::new("s", vec![1.0, 3.0, 2.0], 80.0, 20.0))
                .child(Gauge::new("g", 80.0, 100.0, 80.0))
                .child(Heatmap::new("h", vec![0.0, 1.0, 2.0, 3.0], 2))
                .child(qr_named("pair", "orrery://pair?k=1", Some("QR".into()), cx).unwrap())
                .child(Chart::new(
                    "usage",
                    ChartSpec {
                        width: 240.0,
                        height: 120.0,
                        pad: Pad { left: 30.0, right: 6.0, top: 6.0, bottom: 18.0 },
                        kind: Kind::Area,
                        stacked: true,
                        y_ticks: 4,
                        max_x_labels: 3,
                        categories: ["a", "b", "c", "d"].map(String::from).to_vec(),
                        series: vec![vec![1.0, 2.0, 3.0, 2.0], vec![2.0, 1.0, 1.0, 3.0]],
                    },
                    vec!["x".into(), "y".into()],
                ).table(true).hover(Some(1)))
                .into_any_element(),
        };
        div().size_full().child(el)
    }
}

fn misc(pane: Pane, cx: &mut TestAppContext) -> (gpui::Entity<MiscView>, &mut gpui::VisualTestContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::Galaxy)));
    let (v, vcx) = cx.add_window_view(|window, cx| {
        let frame = cx.focus_handle();
        let split_focus = cx.focus_handle();
        let acc_focus = cx.focus_handle();
        match pane {
            Pane::Split => window.focus(&split_focus, cx),
            Pane::Accordion => window.focus(&acc_focus, cx),
            _ => window.focus(&frame, cx),
        }
        let items = vec![
            CommandItem::new("new", "New session", "Actions", PaletteMode::Actions),
            CommandItem::new("split", "Split pane", "Actions", PaletteMode::Actions),
            CommandItem::new("main", "orrery main", "Sessions", PaletteMode::Sessions),
        ];
        let input = cx.new(|cx| TextInput::search("find".into(), "cmd", cx));
        let mut capture = CaptureModel::new(false);
        capture.start();
        MiscView {
            pane,
            split_focus,
            acc_focus,
            m: Misc {
                cmd: CommandModel::new(items, 32.0, 360.0),
                input,
                scroll: UniformListScrollHandle::new(),
                frame,
                tabs: TabStripModel::new((0..4).map(|i| TabItem::new(&format!("t{i}"), &format!("Tab {i}"))).collect(), 0),
                split: SplitterModel::new(800.0, 300.0, 160.0, 200.0, Axis::Horizontal),
                capture,
                color: ColorModel::from_hex("#3a7bd5"),
                accordion: AccordionModel::new(2, true),
                stepper: StepperModel::new(vec![StepItem::new("a", "A"), StepItem::new("b", "B")]),
                ran: Rc::new(Cell::new(0)),
                closed: Rc::new(Cell::new(0)),
            },
        }
    });
    vcx.run_until_parked();
    (v, vcx)
}

#[gpui::test]
fn command_arrows_enter_tab_and_escape(cx: &mut TestAppContext) {
    let (v, cx) = misc(Pane::Command, cx);
    cx.simulate_keystrokes("down");
    assert_eq!(v.read_with(cx, |h, _| h.m.cmd.activate().map(|i| i.id.to_string())), Some("split".into()));
    cx.simulate_keystrokes("tab");
    assert_eq!(v.read_with(cx, |h, _| h.m.cmd.scope()), Some(PaletteMode::Actions));
    cx.simulate_keystrokes("shift-tab shift-tab");
    assert_eq!(v.read_with(cx, |h, _| h.m.cmd.scope()), Some(PaletteMode::Settings));
    cx.simulate_keystrokes("enter");
    cx.simulate_keystrokes("escape");
    assert_eq!(v.read_with(cx, |h, _| (h.m.ran.get(), h.m.closed.get())), (1, 1));
}

#[gpui::test]
fn tabstrip_keys_digits_and_move(cx: &mut TestAppContext) {
    let (v, cx) = misc(Pane::Tabs, cx);
    cx.simulate_keystrokes("right right");
    assert_eq!(v.read_with(cx, |h, _| h.m.tabs.active), 2);
    cx.simulate_keystrokes("ctrl-1");
    assert_eq!(v.read_with(cx, |h, _| h.m.tabs.active), 0);
    cx.simulate_keystrokes("ctrl-shift-pagedown");
    assert_eq!(v.read_with(cx, |h, _| (h.m.tabs.active, h.m.tabs.tabs[1].id.to_string())), (1, "t0".into()));
    cx.simulate_keystrokes("end");
    assert_eq!(v.read_with(cx, |h, _| h.m.tabs.active), 3);
}

#[gpui::test]
fn splitter_keys_resize_within_limits(cx: &mut TestAppContext) {
    let (v, cx) = misc(Pane::Split, cx);
    cx.simulate_keystrokes("right");
    assert_eq!(v.read_with(cx, |h, _| h.m.split.pos), 316.0);
    cx.simulate_keystrokes("home");
    assert_eq!(v.read_with(cx, |h, _| h.m.split.pos), 160.0);
    cx.simulate_keystrokes("end");
    assert_eq!(v.read_with(cx, |h, _| h.m.split.pos), 600.0);
    cx.simulate_keystrokes("enter");
    assert_eq!(v.read_with(cx, |h, _| h.m.split.pos), 300.0);
}

#[gpui::test]
fn keycapture_records_a_chord_then_stops(cx: &mut TestAppContext) {
    let (v, cx) = misc(Pane::Capture, cx);
    cx.simulate_keystrokes("ctrl-alt-k");
    assert_eq!(v.read_with(cx, |h, _| h.m.capture.keys().to_vec()), vec!["Ctrl".to_owned(), "Alt".to_owned(), "K".to_owned()]);
    let outcome = v.update(cx, |h, _| h.m.capture.feed(&KeyInput { key: "j", ctrl: true, ..KeyInput::default() }, &|_| None));
    assert_eq!(outcome, CaptureOutcome::Ignored);
}

#[gpui::test]
fn accordion_keys_toggle_sections(cx: &mut TestAppContext) {
    let (v, cx) = misc(Pane::Accordion, cx);
    cx.simulate_keystrokes("enter");
    assert!(v.read_with(cx, |h, _| h.m.accordion.is_open(0)));
    cx.simulate_keystrokes("down enter");
    assert_eq!(v.read_with(cx, |h, _| h.m.accordion.open.iter().copied().collect::<Vec<_>>()), vec![1]);
}

#[gpui::test]
fn static_widgets_render_in_every_theme(cx: &mut TestAppContext) {
    let (v, cx) = misc(Pane::Static, cx);
    for id in ThemeId::ALL {
        cx.update(|_, cx| cx.set_global(Theme::load(id)));
        v.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}
