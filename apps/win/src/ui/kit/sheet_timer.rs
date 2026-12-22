use super::sheet::{SheetModel, SheetState, SheetView};
use crate::vm::channels::ChannelError;
use gpui::{AppContext, Context};
use serde_json::Value;
use std::time::Duration;

impl<M: SheetModel> SheetView<M> {
    pub fn turn(&self) -> u64 {
        self.generation
    }

    pub fn expire(&mut self, turn: u64, wait: Duration, cx: &mut Context<Self>) {
        if self.generation == turn && self.state == SheetState::Loading {
            self.generation += 1;
            self.state = SheetState::Failed(crate::ui::i18n::t_args(cx, "sheet.timeout", &[("secs", wait.as_secs().to_string())]));
            cx.notify();
        }
    }

    pub(super) fn arm_timeout(&mut self, turn: u64, wait: Duration, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |v, cx| v.expire(turn, wait, cx));
        })
        .detach();
    }

    pub(super) fn fetch(&mut self, url: String, dest: std::path::PathBuf, cx: &mut Context<Self>) {
        self.busy = true;
        let act = std::mem::take(&mut self.pending);
        let task = cx.background_spawn(async move { crate::vm::local_fetch::fetch_png(&url, &dest) });
        cx.spawn(async move |this, cx| {
            let got = task.await;
            let _ = this.update(cx, |v, cx| {
                v.busy = false;
                v.pending.clone_from(&act);
                let reply = got.map(|f| f.to_value()).map_err(ChannelError::Failed);
                let next = v.model.replied("fetch", &reply, cx);
                v.run(next, None, cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn delay(&mut self, tag: &'static str, wait: Duration, cx: &mut Context<Self>) {
        self.busy = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |v, cx| {
                v.busy = false;
                v.pending = tag.to_owned();
                let next = v.model.replied(tag, &Ok(Value::Null), cx);
                v.run(next, None, cx);
                cx.notify();
            });
        })
        .detach();
    }
}
