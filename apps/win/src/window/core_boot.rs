use crate::app::host_bridge::{UiCall, UiFlags, bridge};
use crate::term::PaneHosts;
use crate::term::hub::HubHost;
use crate::ui::i18n::t;
use crate::vm::commands::{ChannelCommands, SessionCommands};
use crate::vm::core_source::{CoreSlot, CoreSource};
use crate::vm::notify::Notifier;
use crate::vm::source::SessionSource;
use gpui::App;
use std::sync::Arc;

pub struct CoreWiring {
    pub slot: Arc<CoreSlot>,
    pub rx: async_channel::Receiver<UiCall>,
    pub flags: Arc<UiFlags>,
}

pub fn core_source(notifier: Arc<dyn Notifier>, cx: &mut App) -> (Box<dyn SessionSource>, Arc<dyn SessionCommands>, CoreWiring) {
    let slot = CoreSlot::new();
    let (ui, fx, rx, flags) = bridge(notifier, t(cx, "notify.open").to_string());
    let (commands, cmd_rx) = ChannelCommands::pair();
    let source = CoreSource::new(slot.clone(), ui, fx).with_commands(cmd_rx);
    cx.set_global(PaneHosts(Arc::new(HubHost::new(slot.clone()))));
    cx.set_global(crate::app::host_ctx::HostContexts(Arc::new(crate::app::host_ctx_core::CoreContext::new(slot.clone()))));
    cx.set_global(crate::app::toasts::ToastPorts(Arc::new(crate::app::toasts_core::CoreToasts::new(slot.clone()))));
    cx.set_global(crate::vm::channels::ChannelHub(Arc::new(crate::vm::core_source::CoreChannels::new(slot.clone()))));
    let stop = slot.clone();
    cx.on_app_quit(move |_| {
        stop.shutdown();
        async {}
    })
    .detach();
    (Box::new(source), Arc::new(commands), CoreWiring { slot, rx, flags })
}
