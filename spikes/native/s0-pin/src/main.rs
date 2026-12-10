use gpui_kit::{component::label::Label, *};

struct Empty;

impl Render for Empty {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(Label::new("Orrery s0-pin"))
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            eprintln!("s0-pin: run callback");
            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Orrery s0-pin".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Empty)).detach();
            eprintln!("s0-pin: window requested");
        });
}
