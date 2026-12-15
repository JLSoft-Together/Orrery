use crate::app::keymap::bindings;
use crate::app::root::Root;
use crate::boot::args::{SourceKind, StartOpts};
use crate::ui::fonts;
use crate::ui::i18n::{I18n, locale_from_env};
use crate::ui::icons::Assets;
use crate::ui::theme::{Theme, ThemeId};
use crate::vm::dev_core::DevCoreSource;
use crate::vm::fixture::FixtureSource;
use crate::vm::model::VmModel;
use crate::vm::source::SessionSource;
use gpui::{App, AppContext, Bounds, Entity, TitlebarOptions, Window, WindowAppearance, WindowBounds, WindowOptions, px, size};

fn source_for(kind: &SourceKind) -> Box<dyn SessionSource> {
    match kind {
        SourceKind::Fixture => Box::new(FixtureSource::new()),
        SourceKind::DevCore(Some(addr)) => Box::new(DevCoreSource::new(addr.clone())),
        SourceKind::DevCore(None) => Box::new(DevCoreSource::from_env()),
    }
}

pub fn install_globals(opts: &StartOpts, os_dark: bool, cx: &mut App) {
    fonts::register(cx);
    cx.set_global(Theme::load(opts.theme.unwrap_or_else(|| ThemeId::for_os(os_dark))));
    cx.set_global(I18n::new(opts.locale.unwrap_or_else(locale_from_env)));
    cx.bind_keys(bindings());
}

fn apply_start_layout(root: &Entity<Root>, opts: &StartOpts, window: &mut Window, cx: &mut App) {
    let ws = root.read(cx).workspace().clone();
    ws.update(cx, |w, cx| {
        for (i, id) in opts.open.iter().enumerate() {
            if i == 0 {
                w.open_session(id, window, cx);
                if opts.shell {
                    w.new_shell(window, cx);
                    w.open_session(id, window, cx);
                }
                if opts.chat {
                    w.toggle_view(window, cx);
                }
            } else {
                w.open_session_split(id, window, cx);
            }
        }
        if opts.open.is_empty() && opts.shell {
            w.new_shell(window, cx);
        }
    });
}

pub fn run(opts: StartOpts) {
    gpui_kit::application().with_assets(Assets).run(move |cx| {
        let os_dark = matches!(cx.window_appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark);
        install_globals(&opts, os_dark, cx);
        let persist = opts.cache && opts.source != SourceKind::Fixture;
        let src = source_for(&opts.source);
        let vm = cx.new(|cx| VmModel::start(src, persist, cx));
        let (w, h) = opts.size;
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions { title: Some("Orrery".into()), ..Default::default() }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(w), px(h)), cx))),
            window_min_size: Some(size(px(720.0), px(480.0))),
            app_id: Some("dev.ccm.monitor".into()),
            ..Default::default()
        };
        let opts2 = opts.clone();
        let opened = cx.open_window(options, move |window, cx| {
            let root = cx.new(|cx| Root::new(vm, window, cx));
            apply_start_layout(&root, &opts2, window, cx);
            root
        });
        cx.spawn(async move |cx| match opened.await {
            Ok(_handle) => {
                #[cfg(feature = "qa-shot")]
                cx.update(|cx| super::qa_shot::schedule(_handle.into(), cx));
            }
            Err(e) => {
                eprintln!("orrery-win: window failed: {e}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}
