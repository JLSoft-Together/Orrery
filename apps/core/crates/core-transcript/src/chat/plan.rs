use serde_json::Value;

pub const PLAN_STEPS_MAX: usize = 30;
pub const PLAN_STEP_MAX: usize = 160;
pub const PLAN_RECAP_MAX: usize = 300;
pub const PLAN_KEEP: usize = 200;

pub const TOOL_UPDATE_PLAN: &str = "mcp__ccd_turn__update_plan";
pub const TOOL_WRAP_UP: &str = "mcp__ccd_turn__wrap_up";
pub const TOOL_TODO_WRITE: &str = "TodoWrite";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanStatus {
    Pending,
    Active,
    Done,
}

impl PlanStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            PlanStatus::Pending => "pending",
            PlanStatus::Active => "active",
            PlanStatus::Done => "done",
        }
    }

    fn parse(v: &Value) -> PlanStatus {
        match v.as_str() {
            Some("completed") => PlanStatus::Done,
            Some("in_progress") => PlanStatus::Active,
            _ => PlanStatus::Pending,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlanStep {
    pub text: String,
    pub status: PlanStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlanData {
    pub source: &'static str,
    pub steps: Vec<PlanStep>,
    pub recap: Option<String>,
    pub subagents: u32,
}

#[derive(Debug, Default)]
pub struct PlanState {
    pub source: &'static str,
    pub steps: Vec<PlanStep>,
    pub recap: Option<String>,
}

fn steps_of(list: &Value, text_key: &str) -> Option<Vec<PlanStep>> {
    let arr = list.as_array()?;
    Some(
        arr.iter()
            .filter_map(|it| {
                let text = it[text_key].as_str()?.trim();
                (!text.is_empty()).then(|| PlanStep { text: text.to_owned(), status: PlanStatus::parse(&it["status"]) })
            })
            .take(PLAN_KEEP)
            .collect(),
    )
}

fn index_of(v: &Value) -> Option<usize> {
    v.as_u64().and_then(|n| usize::try_from(n).ok()).and_then(|n| n.checked_sub(1))
}

impl PlanState {
    pub fn update_plan(&mut self, input: &Value) -> bool {
        let before = (self.source, self.steps.clone());
        if let Some(steps) = steps_of(&input["items"], "content") {
            self.steps = steps;
            self.source = "desktop";
        }
        for n in input["done"].as_array().into_iter().flatten().filter_map(index_of) {
            if let Some(s) = self.steps.get_mut(n) {
                s.status = PlanStatus::Done;
            }
        }
        if let Some(n) = index_of(&input["start"]).filter(|n| *n < self.steps.len()) {
            for s in self.steps.iter_mut().filter(|s| s.status == PlanStatus::Active) {
                s.status = PlanStatus::Pending;
            }
            self.steps[n].status = PlanStatus::Active;
        }
        if input["advance"] == Value::Bool(true) {
            self.advance();
        }
        before != (self.source, self.steps.clone())
    }

    fn advance(&mut self) {
        let active = self.steps.iter().position(|s| s.status == PlanStatus::Active);
        if let Some(i) = active {
            self.steps[i].status = PlanStatus::Done;
        }
        let from = active.map_or(0, |i| i + 1);
        let next = self.steps.iter().skip(from).position(|s| s.status == PlanStatus::Pending).map(|p| p + from);
        if let Some(i) = next {
            self.steps[i].status = PlanStatus::Active;
        }
    }

    pub fn todo_write(&mut self, input: &Value) -> bool {
        let Some(steps) = steps_of(&input["todos"], "content") else { return false };
        let before = (self.source, self.steps.clone());
        self.steps = steps;
        self.source = "todo";
        before != (self.source, self.steps.clone())
    }

    pub fn wrap_up(&mut self, input: &Value) -> bool {
        let recap = input["recap"].as_str().map(str::trim).filter(|r| !r.is_empty()).map(str::to_owned);
        if recap.is_none() || recap == self.recap {
            return false;
        }
        self.recap = recap;
        true
    }

    pub fn empty(&self, subagents: u32) -> PlanData {
        PlanData { source: self.source, steps: Vec::new(), recap: None, subagents }
    }

    pub fn data(&self, subagents: u32) -> Option<PlanData> {
        (!self.steps.is_empty()).then(|| PlanData { source: self.source, steps: self.steps.clone(), recap: self.recap.clone(), subagents })
    }
}
