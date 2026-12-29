use crate::host::bridge::{UiCall, UiFlags, bridge};
use crate::os::reply::{Outcome, Refusal, RefusalText, Reply, ReplyAsk, install, log_line, run};
use crate::term::PaneHosts;
use crate::term::hub::HubHost;
use crate::ui::i18n::t;
use crate::vm::commands::{ChannelCommands, SessionCommands};
use crate::vm::core_source::{CoreSlot, CoreSource};
use crate::vm::notify::Notifier;
use crate::vm::source::SessionSource;
use gpui::App;
use host_core::facade::{NoticeReplyEvent, notice_reply};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Duration;

const REPLY_WAIT: Duration = Duration::from_secs(5);

pub struct CoreWiring {
    pub slot: Arc<CoreSlot>,
    pub rx: async_channel::Receiver<UiCall>,
    pub flags: Arc<UiFlags>,
}

fn refusal_text(cx: &App) -> RefusalText {
    let s = |key: &str| t(cx, key).to_string();
    RefusalText {
        title: s("notify.reply.title"),
        changed: s("notify.reply.changed"),
        gone: s("notify.reply.gone"),
        busy: s("notify.reply.busy"),
        too_long: s("notify.reply.tooLong"),
        draft: s("notify.reply.draft"),
        text_only: s("notify.reply.textOnly"),
        unreadable: s("notify.reply.unreadable"),
        unavailable: s("notify.reply.unavailable"),
        open: s("notify.open"),
    }
}

pub fn send_reply(slot: &CoreSlot, ask: &ReplyAsk) -> Result<(), String> {
    let core = slot.wait_ready(REPLY_WAIT).ok_or_else(|| "offline".to_owned())?;
    let ev = NoticeReplyEvent { pane_key: ask.pane.clone(), item_id: ask.item.clone(), stamp: ask.stamp.clone(), text: ask.text.clone() };
    catch_unwind(AssertUnwindSafe(|| notice_reply(core, &ev))).unwrap_or_else(|_| Err("failed".to_owned()))
}

fn wire_replies(slot: Arc<CoreSlot>, notifier: Arc<dyn Notifier>, text: RefusalText) {
    let text = Arc::new(text);
    install(Box::new(move |reply: Reply| {
        let refuse = |r: Refusal| {
            crate::boot::log::line(&log_line(Outcome::Refused(r)));
            notifier.post(&text.notification(r));
        };
        let ask = match reply {
            Ok(ask) => ask,
            Err(r) => return refuse(r),
        };
        let (slot, poster, labels) = (slot.clone(), notifier.clone(), text.clone());
        let spawned = std::thread::Builder::new().name("toast-reply".into()).spawn(move || {
            let out = run(&ask, &|a| send_reply(&slot, a), poster.as_ref(), &labels);
            crate::boot::log::line(&log_line(out));
        });
        if spawned.is_err() {
            refuse(Refusal::Unavailable);
        }
    }));
}

pub fn core_source(notifier: Arc<dyn Notifier>, cx: &mut App) -> (Box<dyn SessionSource>, Arc<dyn SessionCommands>, CoreWiring) {
    let slot = CoreSlot::new();
    wire_replies(slot.clone(), notifier.clone(), refusal_text(cx));
    let (ui, fx, rx, flags) = bridge(notifier, t(cx, "notify.open").to_string());
    let (commands, cmd_rx) = ChannelCommands::pair();
    if let Some(prefs) = crate::vm::prefs_store::try_get(cx) {
        slot.set_flags(crate::vm::notify_sync::core_flags(prefs));
    }
    let flag_slot = slot.clone();
    cx.set_global(crate::vm::notify_sync::FlagLink(Arc::new(move |flags| flag_slot.set_flags(flags))));
    let locale = crate::features::settings::locale_id(cx.global::<crate::ui::i18n::I18n>().locale());
    let source = CoreSource::new(slot.clone(), ui, fx).with_commands(cmd_rx).with_locale(locale);
    cx.set_global(PaneHosts(Arc::new(HubHost::new(slot.clone()))));
    cx.set_global(crate::app::host_ctx::HostContexts(Arc::new(crate::app::host_ctx_core::CoreContext::new(slot.clone()))));
    cx.set_global(crate::app::toasts::ToastPorts(Arc::new(crate::app::toasts_core::CoreToasts::new(slot.clone()))));
    cx.set_global(crate::vm::channels::ChannelHub(Arc::new(crate::vm::core_source::CoreChannels::new(slot.clone()))));
    cx.set_global(crate::vm::browsers::BrowserHub(crate::os::browsers::host()));
    let stop = slot.clone();
    cx.on_app_quit(move |cx| {
        super::close::mark_quitting();
        crate::boot::single::begin_close();
        super::visibility::conceal_all(cx);
        crate::features::files::registry::save_then_stop(cx, || stop.shutdown());
        async {}
    })
    .detach();
    (Box::new(source), Arc::new(commands), CoreWiring { slot, rx, flags })
}
