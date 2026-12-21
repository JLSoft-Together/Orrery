use super::channels::{Reply, hub};
use super::onboarding::{self as ob, Line, line_of};
use super::prefs::Prefs;
use gpui::{App, AppContext, Global, Window};
use std::rc::Rc;

pub type OpenSetup = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone, Default)]
pub struct SetupChip {
    pub pending: Vec<String>,
    pub open: Option<OpenSetup>,
}

impl Global for SetupChip {}

pub fn line_from(r: &Reply) -> Line {
    line_of(r.as_ref().ok().and_then(|v| v.as_str().or_else(|| v.get("state").and_then(|s| s.as_str()))))
}

pub fn left(prefs: Option<&Prefs>, pending: &[String]) -> Option<usize> {
    let p = prefs?;
    ob::chip_shown(p, pending).then_some(pending.len())
}

pub fn shown(cx: &App) -> Option<usize> {
    let chip = cx.try_global::<SetupChip>()?;
    chip.open.as_ref()?;
    left(super::prefs_store::try_get(cx), &chip.pending)
}

pub fn opener(cx: &App) -> Option<OpenSetup> {
    cx.try_global::<SetupChip>().and_then(|c| c.open.clone())
}

pub fn install(open: OpenSetup, cx: &mut App) {
    let pending = cx.try_global::<SetupChip>().map(|c| c.pending.clone()).unwrap_or_default();
    cx.set_global(SetupChip { pending, open: Some(open) });
}

pub fn publish(pending: Vec<String>, cx: &mut App) {
    let open = cx.try_global::<SetupChip>().and_then(|c| c.open.clone());
    cx.set_global(SetupChip { pending, open });
    cx.refresh_windows();
}

pub fn publish_lines(status_line: Line, hooks: Line, cx: &mut App) {
    let pending = super::prefs_store::try_get(cx).map(|p| ob::pending(p, status_line, hooks)).unwrap_or_default();
    publish(pending, cx);
}

pub fn refresh(cx: &mut App) {
    let channels = hub(cx);
    let task = cx.background_spawn(async move { (line_from(&channels.call(ob::STATUS_LINE, &[])), line_from(&channels.call(ob::HOOKS, &[]))) });
    cx.spawn(async move |cx| {
        let (line, hooks) = task.await;
        cx.update(|cx| publish_lines(line, hooks, cx));
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::channels::ChannelError;
    use serde_json::json;

    #[test]
    fn chip_counts_only_when_setup_is_open() {
        let mut p = Prefs::default();
        let pending = vec!["hooks".to_owned(), "toast".to_owned()];
        assert_eq!(left(Some(&p), &pending), Some(2));
        assert_eq!(left(Some(&p), &[]), None);
        assert_eq!(left(None, &pending), None);
        p.onboarding.setup_hidden = true;
        assert_eq!(left(Some(&p), &pending), None);
        p.onboarding.setup_hidden = false;
        p.onboarding.setup_done = true;
        assert_eq!(left(Some(&p), &pending), None);
    }

    #[test]
    fn bridge_replies_map_to_lines() {
        assert_eq!(line_from(&Ok(json!("ours"))), Line::On);
        assert_eq!(line_from(&Ok(json!({ "state": "none" }))), Line::Off);
        assert_eq!(line_from(&Err(ChannelError::Offline)), Line::Unavailable);
    }

    #[gpui::test]
    fn chip_needs_an_opener_and_pending_items(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::window::main_win::install_globals(&crate::boot::args::StartOpts { prefs: false, ..Default::default() }, false, cx);
            publish(vec!["hooks".into()], cx);
            assert_eq!(shown(cx), None);
            install(Rc::new(|_, _| {}), cx);
            assert!(crate::vm::prefs_store::try_get(cx).is_some());
            assert_eq!(shown(cx), Some(1));
            publish(vec!["hooks".into(), "toast".into(), "notify".into()], cx);
            assert_eq!(shown(cx), Some(3));
            publish_lines(Line::On, Line::On, cx);
            let left = crate::vm::prefs_store::try_get(cx).map(|p| ob::pending(p, Line::On, Line::On).len()).unwrap_or(0);
            assert_eq!(shown(cx), (left > 0).then_some(left));
            publish(Vec::new(), cx);
            assert_eq!(shown(cx), None);
        });
    }
}
