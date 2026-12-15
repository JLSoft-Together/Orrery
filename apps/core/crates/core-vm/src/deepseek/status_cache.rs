use super::gate::DeepSeekStatus;

pub const STATUS_TTL_MS: i64 = 60_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefreshLevel {
    Cache,
    Page,
    Cli,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefreshPlan {
    Cached,
    Join,
    Ask { fresh: bool },
}

#[derive(Debug, Clone, Default)]
pub struct StatusCache {
    status: Option<DeepSeekStatus>,
    at: i64,
    inflight: bool,
}

impl StatusCache {
    pub fn status(&self) -> Option<&DeepSeekStatus> {
        self.status.as_ref()
    }

    pub fn plan(&mut self, level: RefreshLevel, clock: i64) -> RefreshPlan {
        if level == RefreshLevel::Cache {
            if self.status.is_some() && clock - self.at < STATUS_TTL_MS {
                return RefreshPlan::Cached;
            }
            if self.inflight {
                return RefreshPlan::Join;
            }
        }
        self.inflight = true;
        RefreshPlan::Ask { fresh: level == RefreshLevel::Cli }
    }

    pub fn settle(&mut self, reply: Option<DeepSeekStatus>, clock: i64) {
        self.inflight = false;
        if let Some(s) = reply {
            self.status = Some(s);
            self.at = clock;
        }
    }

    pub fn fail(&mut self) {
        self.inflight = false;
    }
}
