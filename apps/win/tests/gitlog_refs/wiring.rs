use super::rig::Hub;
use gpui::{AnyView, Context, IntoElement, ParentElement, Render, Styled, TestAppContext, Window, div, px, size};
use orrery_win::app::tools::AppToolPanes;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::gitlog::LogView;
use orrery_win::app::root::{Page, Root};
use orrery_win::features::settings::SettingsPage;
use orrery_win::features::workspace::ToolPanes;
use orrery_win::features::workspace::layout::ToolTab;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::channels::{ChannelHub, Channels};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::prefs::Prefs;
use orrery_win::vm::prefs_store::PrefsStore;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;
use std::time::Duration;

struct Host(AnyView);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

#[gpui::test]
fn manage_accounts_in_an_app_made_log_opens_the_integrations_page(cx: &mut TestAppContext) {
    let shared: Arc<dyn Channels> = Arc::new(Hub::default());
    let vm = cx.update(|cx| {
        use gpui::AppContext;
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(PrefsStore::memory(Prefs::default()));
        cx.set_global(ChannelHub(shared));
        cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx))
    });
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, _) = cx.add_window_view(|window, cx| Root::new(vm.clone(), services.clone(), window, cx));
    let panes = AppToolPanes { services, vm: vm.downgrade() };
    let (host, vcx) = cx.add_window_view(|window, cx| Host(panes.create(&ToolTab::Log { repo: "/r/app".into() }, window, cx)));
    vcx.simulate_resize(size(px(1200.0), px(860.0)));
    let settle = |cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(400));
        cx.run_until_parked();
    };
    settle(vcx);
    let log = host.read_with(vcx, |h, _| h.0.clone()).downcast::<LogView>().unwrap_or_else(|_| panic!("log view"));
    log.update_in(vcx, |v, window, cx| v.open_push(window, cx));
    settle(vcx);
    assert!(log.read_with(vcx, |v, _| v.push_form().is_some()));
    log.update_in(vcx, |v, _, cx| v.manage_accounts(cx));
    settle(vcx);
    assert!(log.read_with(vcx, |v, _| v.push_form().is_none()));
    let (page, settings) = vcx.update(|_, cx| {
        let r = root.read(cx);
        (r.page(), r.settings().map(|s| s.read(cx).page()))
    });
    assert_eq!(page, Page::Settings);
    assert_eq!(settings, Some(SettingsPage::Integrations));
}
