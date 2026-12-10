use std::sync::Arc;

use gpui::AsyncApp;

use crate::log::{epoch_ms, line};
use crate::scenario::sleep;
use crate::toast_xml::{Toast, action_count, sample, sample_reply};
use crate::win::{aumid, toast};

pub struct Activation {
    pub rx: async_channel::Receiver<(String, Option<String>, u128)>,
    pub cb: toast::OnActivated,
}

pub fn activation() -> Activation {
    let (tx, rx) = async_channel::unbounded();
    let cb: toast::OnActivated = Arc::new(move |args, input| {
        let _ = tx.try_send((args, input, epoch_ms()));
    });
    Activation { rx, cb }
}

pub fn show_logged(label: &'static str, t: Toast, cb: Option<toast::OnActivated>) {
    let actions = action_count(&t);
    let tag = t.tag.clone();
    toast::run_on_worker(move || {
        let t0 = epoch_ms();
        let r = toast::show(aumid::AUMID, &t, cb);
        let h = toast::health(aumid::AUMID);
        line("TOAST_SHOW", &format!("label={label} tag={tag} actions={actions} ok={} health={h} history={:?} ms={}", r.is_ok(), toast::history_count(aumid::AUMID), epoch_ms() - t0));
        if let Err(e) = r {
            line("TOAST_SHOW_ERR", &format!("label={label} {e}"));
        }
    });
}

pub async fn drain_activations(cx: &mut AsyncApp, act: &Activation, expect_reply: Option<&str>, hold_ms: u64) {
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_millis() < hold_ms as u128 {
        while let Ok((args, input, at)) = act.rx.try_recv() {
            let reply = input.as_deref().map(|s| format!("len={} equals_expected={}", s.chars().count(), Some(s) == expect_reply)).unwrap_or_else(|| "none".into());
            line("TOAST_ACTIVATED", &format!("args={args} reply={reply} epoch_ms={at}"));
        }
        sleep(cx, 25).await;
    }
}

pub fn s3(act: &Activation) {
    show_logged("s3-six-actions", sample("s3", "pane-a"), Some(act.cb.clone()));
}

pub async fn s3_limit(cx: &mut AsyncApp) {
    let mut five = sample("s3-five", "pane-a");
    five.snooze = None;
    show_logged("s3-five-actions", five, None);
    sleep(cx, 1500).await;
}

pub async fn s4_cold(cx: &mut AsyncApp) {
    show_logged("s4-cold", sample("s4", "pane-b"), None);
    sleep(cx, 2500).await;
    line("S4_EXITING", "process exits now, toast stays in Action Center");
}

pub async fn s5(cx: &mut AsyncApp) {
    let had = aumid::registered();
    let removed = aumid::unregister();
    line("S5_UNREGISTERED", &format!("was_registered={had} removed={removed} now_registered={}", aumid::registered()));
    show_logged("s5-aumid-missing", sample("s5a", "pane-c"), None);
    sleep(cx, 3000).await;
    let reg = aumid::register();
    line("S5_REGISTERED", &format!("ok={} now_registered={}", reg.is_ok(), aumid::registered()));
    show_logged("s5-aumid-present", sample("s5b", "pane-c"), None);
    sleep(cx, 3000).await;
}

pub fn s9(act: &Activation) {
    show_logged("s9-reply", sample_reply("s9", "pane-d"), Some(act.cb.clone()));
}
