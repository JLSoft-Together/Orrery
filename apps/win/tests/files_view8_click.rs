#![cfg(feature = "qa-shot")]

use gpui::{AppContext, AsyncApp, Bounds, Context, Entity, IntoElement, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, PlatformInput, Render, Styled, Window, WindowBounds, WindowOptions, div, point, px, size};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::FilesView;
use orrery_win::ui::theme::Theme;
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::files::SampleFileSource;
use orrery_win::window::main_win::install_globals;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

struct Host(Entity<FilesView>);

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>();
        div().size_full().bg(t.canvas).text_color(t.ink).child(self.0.clone())
    }
}

#[test]
#[ignore]
fn a_real_window_click_on_a_markdown_link_opens_the_target_file() {
    let fake = Arc::new(FakeChannels::default().with("ccm:read-file", json!({"kind": "text", "text": "Go to [the guide](docs/n.md) now.\n"})));
    let hub = fake.clone();
    gpui_kit::application().with_assets(orrery_win::ui::icons::Assets).with_quit_mode(gpui::QuitMode::Explicit).run(move |cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(hub));
        let bounds = Bounds::new(point(px(-30000.0), px(-30000.0)), size(px(1280.0), px(800.0)));
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), focus: false, ..Default::default() };
        let view = cx.new(|cx| {
            let mut v = FilesView::new("/r".into(), Arc::new(SampleFileSource), cx);
            v.open_file("/r/README.md", None, cx);
            v
        });
        let opened = cx.open_window(options, move |_, cx| cx.new(|_| Host(view)));
        let fake = fake.clone();
        cx.spawn(async move |cx: &mut AsyncApp| {
            let Ok(win) = opened.await else { std::process::exit(2) };
            for _ in 0..6 {
                cx.background_executor().timer(Duration::from_millis(150)).await;
                let _ = win.update(cx, |_, window, _| window.refresh());
            }
            for y in (90..130).step_by(5) {
                for x in (380..580).step_by(8) {
                    let at = point(px(x as f32), px(y as f32));
                    let _ = win.update(cx, |_, window, cx| {
                        window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::none() }), cx);
                        window.refresh();
                    });
                    cx.background_executor().timer(Duration::from_millis(40)).await;
                    let _ = win.update(cx, |_, window, cx| {
                        window.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::none(), click_count: 1, first_mouse: false }), cx);
                        window.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::none(), click_count: 1 }), cx);
                    });
                    cx.background_executor().timer(Duration::from_millis(80)).await;
                    let reads: Vec<String> = fake.calls().iter().filter(|(c, _)| c == "ccm:read-file").filter_map(|(_, a)| a[0].as_str().map(|s| s.replace('\\', "/"))).collect();
                    if reads.last().map(String::as_str) == Some("/r/docs/n.md") {
                        eprintln!("click ok at {x},{y}");
                        std::process::exit(0);
                    }
                }
            }
            eprintln!("click FAIL: {:?}", fake.calls().len());
            std::process::exit(1);
        })
        .detach();
    });
}
