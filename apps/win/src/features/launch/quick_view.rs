use super::quick::{NavKey, QuickKind, QuickRow, action_for, rows, step};
use super::resume::{RESUME_SHOWN, hidden, safe_cwd, visible, when};
use super::view::{LaunchEvent, NewSessionView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, OptionSpec};
use crate::ui::tokens::Space;
use crate::vm::launch::LaunchRequest;
use gpui::{AnyElement, Context, IntoElement, PathPromptOptions, SharedString, div, prelude::*};

fn icon_of(kind: QuickKind) -> Icon {
    match kind {
        QuickKind::DevUrl | QuickKind::Browser => Icon::Globe,
        QuickKind::OpenFile => Icon::File,
        QuickKind::Changes => Icon::Diff,
        QuickKind::Log => Icon::Commit,
        QuickKind::Browse => Icon::Folder,
        QuickKind::Home => Icon::Desktop,
    }
}

impl NewSessionView {
    fn quick_rows(&self) -> Vec<QuickRow> {
        rows(self.model.quick_ctx(self.browsing))
    }

    pub(super) fn nav_keys(&self) -> Vec<NavKey> {
        let list = self.model.resumes_here();
        let mut keys: Vec<NavKey> = visible(list, self.more).iter().map(|r| NavKey::Resume(r.id.clone())).collect();
        if list.len() > RESUME_SHOWN {
            keys.push(NavKey::More);
        }
        keys.extend(self.quick_rows().iter().filter(|r| r.enabled()).map(|r| NavKey::Quick(r.kind)));
        keys
    }

    pub fn selected(&self) -> Option<&NavKey> {
        self.sel.as_ref()
    }

    pub(super) fn move_sel(&mut self, back: bool, cx: &mut Context<Self>) {
        self.sel = step(&self.nav_keys(), self.sel.as_ref(), back);
        cx.notify();
    }

    pub(super) fn run_selected(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(key) = self.sel.clone().filter(|k| self.nav_keys().contains(k)) else { return false };
        self.run_nav(key, cx);
        true
    }

    pub(super) fn run_nav(&mut self, key: NavKey, cx: &mut Context<Self>) {
        match key {
            NavKey::Resume(id) => self.resume(&id, cx),
            NavKey::More => {
                self.more = !self.more;
                cx.notify();
            }
            NavKey::Quick(kind) => self.quick(kind, cx),
        }
    }

    fn resume(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        let Some(r) = self.model.resume_request(id) else { return };
        let Some(cwd) = r.cwd.clone() else { return };
        self.checking = true;
        self.error = None;
        cx.notify();
        let task = cx.background_spawn(async move { std::path::Path::new(&cwd).is_dir() });
        cx.spawn(async move |this, cx| {
            let exists = task.await;
            let _ = this.update(cx, |v, cx| {
                v.checking = false;
                if exists {
                    v.model.remember = false;
                    cx.emit(LaunchEvent::Create(Box::new(r)));
                } else {
                    v.error = Some(t(cx, "launch.resume.gone"));
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn refuse_resume(&mut self, cx: &mut Context<Self>) {
        self.error = Some(t(cx, "launch.resume.live"));
        cx.notify();
    }

    fn quick(&mut self, kind: QuickKind, cx: &mut Context<Self>) {
        if self.busy() || !self.quick_rows().iter().any(|r| r.kind == kind && r.enabled()) {
            return;
        }
        match kind {
            QuickKind::Browse => self.browse(cx),
            QuickKind::Home => self.launch_in(None, cx),
            _ => {
                if let Some(a) = action_for(kind, self.model.quick_project()) {
                    cx.emit(LaunchEvent::Quick(a));
                }
            }
        }
    }

    fn launch_in(&mut self, cwd: Option<String>, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        let mut r = LaunchRequest::local(cwd, self.model.agent);
        r.model = self.model.model.clone();
        self.model.remember = false;
        cx.emit(LaunchEvent::Create(Box::new(r)));
    }

    fn browse(&mut self, cx: &mut Context<Self>) {
        if self.browsing {
            return;
        }
        self.browsing = true;
        cx.notify();
        let answer = cx.prompt_for_paths(PathPromptOptions { files: false, directories: true, multiple: false, prompt: None });
        cx.spawn(async move |this, cx| {
            let picked = answer.await.ok().and_then(Result::ok).flatten().and_then(|p| p.into_iter().next()).map(|p| p.to_string_lossy().into_owned()).filter(|p| safe_cwd(p));
            let _ = this.update(cx, |v, cx| {
                v.browsing = false;
                if let Some(p) = picked {
                    v.launch_in(Some(p), cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn resume_section(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.model.show_resume() {
            return None;
        }
        let list = self.model.resumes_here();
        let project = crate::vm::share::name(cx, &self.model.project_info().map(|p| p.name.clone()).unwrap_or_default());
        let mut col = div().flex().flex_col().gap(Space::XS);
        if list.is_empty() {
            col = col.child(kit::caption(t(cx, "launch.resume.none"), cx));
        }
        for r in visible(list, self.more) {
            let key = NavKey::Resume(r.id.clone());
            let spec = OptionSpec { title: SharedString::from(crate::vm::share::name(cx, &r.name)), subtitle: Some(SharedString::from(when(&r.ended_at))), selected: self.sel.as_ref() == Some(&key), disabled: false, compact: true };
            let id = SharedString::from(format!("launch-resume-{}", r.id));
            col = col.child(kit::option_card(id, spec, Some(Icon::History), None, cx).on_click(cx.listener(move |this, _, _, cx| this.run_nav(key.clone(), cx))));
        }
        if list.len() > RESUME_SHOWN {
            let label = if self.more { t(cx, "launch.resume.less") } else { t_args(cx, "launch.resume.more", &[("n", hidden(list.len(), false).to_string())]) };
            let icon = if self.more { Icon::ChevronUp } else { Icon::ChevronDown };
            let on = self.sel.as_ref() == Some(&NavKey::More);
            col = col.child(kit::filter_chip("launch-resume-more", Some(icon), label, None, on, cx).on_click(cx.listener(|this, _, _, cx| this.run_nav(NavKey::More, cx))));
        }
        Some(kit::field_group(t_args(cx, "launch.resume", &[("project", project)]), col, cx).into_any_element())
    }

    pub(super) fn quick_section(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut col = div().flex().flex_col().gap(Space::XS);
        for r in self.quick_rows() {
            let kind = r.kind;
            let spec = OptionSpec { title: t(cx, kind.key()), subtitle: r.reason.map(|k| t(cx, k)), selected: self.sel.as_ref() == Some(&NavKey::Quick(kind)), disabled: !r.enabled(), compact: true };
            let id = SharedString::from(format!("launch-q-{}", kind.id()));
            col = col.child(kit::option_card(id, spec, Some(icon_of(kind)), None, cx).on_click(cx.listener(move |this, _, _, cx| this.run_nav(NavKey::Quick(kind), cx))));
        }
        kit::field_group(t(cx, "launch.quick"), col, cx).into_any_element()
    }
}
