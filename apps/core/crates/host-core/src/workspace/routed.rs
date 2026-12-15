use std::sync::{Arc, Weak};
use std::time::Duration;

use serde_json::Value;

use crate::core::HostCore;
use crate::workspace::service::ServiceLink;
use crate::workspace::{Asked, Caller, WorkspaceAction, WorkspaceHost};

pub use crate::workspace::service::route::{route, Phase, Route, PHASE};

type PageSource = Box<dyn Fn() -> Option<Arc<dyn WorkspaceHost>> + Send + Sync>;

pub struct RoutedWorkspace {
    phase: Phase,
    page: PageSource,
    native: Arc<dyn WorkspaceHost>,
    core: Option<Weak<HostCore>>,
}

pub const NATIVE_PHASE: Phase = Phase::P5;

impl RoutedWorkspace {
    pub fn for_core(core: Weak<HostCore>) -> RoutedWorkspace {
        let page_core = core.clone();
        let mut me = RoutedWorkspace::new(PHASE, Box::new(move || page_core.upgrade().and_then(|c| c.page()).map(|p| p as Arc<dyn WorkspaceHost>)), Arc::new(ServiceLink::new(core.clone())));
        me.core = Some(core);
        me
    }

    pub fn new(phase: Phase, page: PageSource, native: Arc<dyn WorkspaceHost>) -> RoutedWorkspace {
        RoutedWorkspace { phase, page, native, core: None }
    }

    pub fn phase(&self) -> Phase {
        let native_core = self.core.as_ref().and_then(Weak::upgrade).is_some_and(|c| c.is_native());
        if native_core {
            self.phase.max(NATIVE_PHASE)
        } else {
            self.phase
        }
    }

    pub fn route_of(&self, action: WorkspaceAction) -> Route {
        route(self.phase(), action)
    }

    fn page(&self) -> Option<Arc<dyn WorkspaceHost>> {
        (self.page)()
    }
}

impl WorkspaceHost for RoutedWorkspace {
    fn ready(&self) -> bool {
        if self.phase() >= NATIVE_PHASE {
            return self.native.ready();
        }
        self.page().is_some_and(|p| p.ready())
    }

    fn ask(&self, action: WorkspaceAction, args: Value, caller: &Caller, deadline: Duration) -> Asked {
        match self.route_of(action) {
            Route::Native => self.native.ask(action, args, caller, deadline),
            Route::Page => match self.page() {
                Some(page) => page.ask(action, args, caller, deadline),
                None => Asked::Offline,
            },
        }
    }

    fn focus_terminal(&self, terminal: &str, deadline: Duration) -> bool {
        self.page().is_some_and(|p| p.focus_terminal(terminal, deadline))
    }

    fn save_all_editors(&self, deadline: Duration) -> bool {
        self.page().is_some_and(|p| p.save_all_editors(deadline))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use serde_json::json;

    use super::*;
    use crate::testing::FakeWorkspace;

    fn caller() -> Caller {
        Caller::Mcp { pane: "p1".into() }
    }

    #[test]
    fn workspace_routing_matrix() {
        let p4 = ["owner.notify", "file.editors", "run.app", "run.status", "run.log"];
        for phase in Phase::ALL {
            for action in WorkspaceAction::ALL {
                let want = match phase {
                    Phase::P3 => Route::Page,
                    Phase::P4 if p4.contains(&action.as_str()) => Route::Native,
                    Phase::P4 => Route::Page,
                    _ => Route::Native,
                };
                assert_eq!(route(phase, *action), want, "{phase:?} {}", action.as_str());
            }
        }
        assert_eq!(PHASE, Phase::P4);
        assert!(Phase::ALL.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn p4_sends_run_and_notes_to_the_service_without_a_page() {
        let native = Arc::new(FakeWorkspace::new().online().reply(WorkspaceAction::RunStatus, json!("native")));
        let routed = RoutedWorkspace::new(Phase::P4, Box::new(|| None), native.clone());
        assert_eq!(routed.ask(WorkspaceAction::RunStatus, json!({}), &caller(), Duration::ZERO), Asked::Reply(json!("native")));
        assert_eq!(routed.ask(WorkspaceAction::SessionList, json!({}), &caller(), Duration::ZERO), Asked::Offline);
        assert_eq!(native.calls().len(), 1);
    }

    #[test]
    fn page_routes_go_to_the_fallback_page_or_answer_offline() {
        let slot: Arc<Mutex<Option<Arc<dyn WorkspaceHost>>>> = Arc::new(Mutex::new(None));
        let source = slot.clone();
        let native = Arc::new(FakeWorkspace::new().online().reply(WorkspaceAction::SessionList, json!("native")));
        let routed = RoutedWorkspace::new(Phase::P3, Box::new(move || crate::sync::lock(&source).clone()), native.clone());
        assert!(!routed.ready());
        assert_eq!(routed.ask(WorkspaceAction::SessionList, json!({}), &caller(), Duration::ZERO), Asked::Offline);
        assert!(!routed.focus_terminal("t1", Duration::ZERO));
        assert!(!routed.save_all_editors(Duration::ZERO));
        let page = Arc::new(FakeWorkspace::new().online().reply(WorkspaceAction::SessionList, json!("page")));
        *crate::sync::lock(&slot) = Some(page.clone());
        assert!(routed.ready());
        assert_eq!(routed.ask(WorkspaceAction::SessionList, json!({ "a": 1 }), &caller(), Duration::ZERO), Asked::Reply(json!("page")));
        assert_eq!(page.calls()[0].args, json!({ "a": 1 }));
        assert!(native.calls().is_empty());
        routed.focus_terminal("t1", Duration::ZERO);
        assert_eq!(*crate::sync::lock(&page.focused), vec!["t1".to_owned()]);
    }
}
