use super::plan::{self, PlanData};
use super::{Body, Builder, Item};
use serde_json::Value;

impl Builder {
    fn plan_data(&self) -> Option<PlanData> {
        let running = self.agents.len() as u32;
        match self.plan.data(running) {
            Some(d) => Some(d),
            None if self.plan_ix.is_some() => Some(self.plan.empty(running)),
            None => None,
        }
    }

    pub(super) fn plan_sync(&mut self, at: Option<i64>) {
        let Some(data) = self.plan_data() else { return };
        match self.plan_ix {
            Some(ix) => {
                let item = &mut self.items[ix];
                let next = Body::Plan(data);
                if item.body != next {
                    let fresh = item.rev == 0 && item.dirty;
                    item.body = next;
                    if !fresh {
                        item.bump();
                    }
                }
            }
            None => {
                let turn = self.turn.unwrap_or(0);
                let item = Item::new(format!("p:{turn}"), turn + 2, at, self.turn, Body::Plan(data));
                let ix = self.push(item);
                self.plan_ix = Some(ix);
            }
        }
    }

    pub(super) fn plan_tool(&mut self, at: Option<i64>, name: &str, input: &Value) {
        match name {
            plan::TOOL_UPDATE_PLAN => self.plan.update_plan(input),
            plan::TOOL_WRAP_UP => self.plan.wrap_up(input),
            plan::TOOL_TODO_WRITE => self.plan.todo_write(input),
            _ => return,
        };
        self.plan_sync(at);
    }

    pub(super) fn agent_started(&mut self, at: Option<i64>, id: &str) {
        if self.agents.insert(id.to_owned()) && self.plan_ix.is_some() {
            self.plan_sync(at);
        }
    }

    pub(super) fn agent_ended(&mut self, at: Option<i64>, id: &str) {
        if self.agents.remove(id) && self.plan_ix.is_some() {
            self.plan_sync(at);
        }
    }

    pub(super) fn agents_reset(&mut self, at: Option<i64>) {
        if !self.agents.is_empty() {
            self.agents.clear();
            if self.plan_ix.is_some() {
                self.plan_sync(at);
            }
        }
    }

    pub(super) fn session_seen(&mut self, at: Option<i64>, id: &str) {
        match self.session.as_deref() {
            Some(cur) if cur == id => {}
            Some(_) => {
                self.session = Some(id.to_owned());
                self.agents_reset(at);
            }
            None => self.session = Some(id.to_owned()),
        }
    }
}
