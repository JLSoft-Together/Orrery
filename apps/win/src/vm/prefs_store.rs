use super::prefs::{self, Prefs};
use gpui::{App, AppContext, Global};
use std::path::PathBuf;

pub struct PrefsStore {
    pub prefs: Prefs,
    dir: Option<PathBuf>,
    save_pending: bool,
}

impl Global for PrefsStore {}

impl PrefsStore {
    pub fn load(dir: Option<PathBuf>) -> PrefsStore {
        let prefs = dir.as_deref().map(prefs::load_from).unwrap_or_default();
        PrefsStore { prefs, dir, save_pending: false }
    }

    pub fn memory(prefs: Prefs) -> PrefsStore {
        PrefsStore { prefs, dir: None, save_pending: false }
    }

    pub fn seed_with(&mut self, f: impl FnOnce(&mut Prefs) -> bool) -> bool {
        let Some(dir) = self.dir.clone() else { return false };
        if !f(&mut self.prefs) {
            return false;
        }
        self.prefs = std::mem::take(&mut self.prefs).sanitized();
        if let Err(e) = prefs::save_to(&dir, &self.prefs) {
            eprintln!("orrery-win: prefs not saved: {e}");
        }
        true
    }
}

pub fn get(cx: &App) -> &Prefs {
    &cx.global::<PrefsStore>().prefs
}

pub fn dir(cx: &App) -> Option<PathBuf> {
    cx.try_global::<PrefsStore>().and_then(|s| s.dir.clone())
}

pub fn try_get(cx: &App) -> Option<&Prefs> {
    cx.try_global::<PrefsStore>().map(|s| &s.prefs)
}

pub fn update(cx: &mut App, f: impl FnOnce(&mut Prefs)) {
    let Some(before) = try_get(cx).cloned() else { return };
    change(cx, f);
    super::notify_sync::push(&before, get(cx), cx);
}

pub fn mirror_notify(cx: &mut App, settings: &serde_json::Value) {
    if cx.has_global::<PrefsStore>() {
        change(cx, |p| super::notify_sync::mirror(p, settings));
    }
}

fn change(cx: &mut App, f: impl FnOnce(&mut Prefs)) {
    let store = cx.global_mut::<PrefsStore>();
    let before = store.prefs.clone();
    f(&mut store.prefs);
    if store.prefs == before || store.dir.is_none() || store.save_pending {
        return;
    }
    store.save_pending = true;
    cx.spawn(async move |cx| {
        cx.background_executor().timer(std::time::Duration::from_millis(400)).await;
        let Some((dir, snap)) = cx.update(|cx| {
            let s = cx.global_mut::<PrefsStore>();
            s.save_pending = false;
            s.dir.clone().map(|d| (d, s.prefs.clone()))
        }) else {
            return;
        };
        let task = cx.background_spawn(async move { prefs::save_to(&dir, &snap) });
        if let Err(e) = task.await {
            eprintln!("orrery-win: prefs not saved: {e}");
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::launch::LaunchAgent;
    use gpui::TestAppContext;

    #[gpui::test]
    fn update_saves_to_disk(cx: &mut TestAppContext) {
        let dir = std::env::temp_dir().join(format!("orrery-win-prefs-store-{}", std::process::id()));
        let d2 = dir.clone();
        cx.update(|cx| cx.set_global(PrefsStore::load(Some(d2))));
        cx.update(|cx| update(cx, |p| p.last_agent = Some(LaunchAgent::Codex)));
        cx.executor().advance_clock(std::time::Duration::from_secs(1));
        cx.run_until_parked();
        assert_eq!(prefs::load_from(&dir).last_agent, Some(LaunchAgent::Codex));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
