use std::sync::{Arc, Weak};
use std::time::Duration;

use serde_json::Value;

use crate::core::HostCore;
use crate::workspace::{Asked, Caller, NullWorkspace, WorkspaceAction, WorkspaceHost};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Native,
    Page,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Phase {
    P3,
    P4,
    P5,
    P6,
    P7,
    P8,
    P9,
    P10,
    P11,
}

impl Phase {
    pub const ALL: [Phase; 9] = [Phase::P3, Phase::P4, Phase::P5, Phase::P6, Phase::P7, Phase::P8, Phase::P9, Phase::P10, Phase::P11];
}

pub const PHASE: Phase = Phase::P3;

pub fn route(phase: Phase, action: WorkspaceAction) -> Route {
    match (phase, action) {
        (Phase::P3, _) => Route::Page,
        _ => Route::Page,
    }
}

type PageSource = Box<dyn Fn() -> Option<Arc<dyn WorkspaceHost>> + Send + Sync>;

pub struct RoutedWorkspace {
    phase: Phase,
    page: PageSource,
    native: Arc<dyn WorkspaceHost>,
}

impl RoutedWorkspace {
    pub fn for_core(core: Weak<HostCore>) -> RoutedWorkspace {
        RoutedWorkspace::new(PHASE, Box::new(move || core.upgrade().and_then(|c| c.page()).map(|p| p as Arc<dyn WorkspaceHost>)), Arc::new(NullWorkspace))
    }

    pub fn new(phase: Phase, page: PageSource, native: Arc<dyn WorkspaceHost>) -> RoutedWorkspace {
        RoutedWorkspace { phase, page, native }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn route_of(&self, action: WorkspaceAction) -> Route {
        route(self.phase, action)
    }

    fn page(&self) -> Option<Arc<dyn WorkspaceHost>> {
        (self.page)()
    }
}

impl WorkspaceHost for RoutedWorkspace {
    fn ready(&self) -> bool {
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
        let rows: Vec<(Phase, Route)> = vec![(Phase::P3, Route::Page)];
        for (phase, want) in rows {
            for action in WorkspaceAction::ALL {
                assert_eq!(route(phase, *action), want, "{phase:?} {}", action.as_str());
            }
        }
        assert_eq!(PHASE, Phase::P3);
        assert!(Phase::ALL.windows(2).all(|w| w[0] < w[1]));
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
