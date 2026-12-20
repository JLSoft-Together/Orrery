use crate::js::js_space;

pub const BOOT_MAX_MS: u64 = 30_000;
pub const BOOT_SLOW_MS: u64 = 3_000;

pub fn boot_done(lines: &[String]) -> bool {
    lines.iter().any(|l| l.chars().any(|c| !js_space(c) && c != '\u{2800}'))
}

pub fn should_boot(spawn_preset: Option<&str>) -> bool {
    spawn_preset.is_some_and(|p| p != "shell")
}

pub const MCP_GRACE_MS: u64 = 30_000;
pub const RESIZE_DEBOUNCE_MS: u64 = 150;
pub const SHRINK_FIT_DELAY_MS: u64 = 100;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BootClock {
    started_at: Option<u64>,
    elapsed: u64,
}

impl BootClock {
    pub fn start(&mut self, now_ms: u64) {
        self.started_at = Some(now_ms);
        self.elapsed = 0;
    }

    pub fn stop(&mut self) {
        self.started_at = None;
    }

    pub fn active(&self) -> bool {
        self.started_at.is_some()
    }

    pub fn elapsed_ms(&self) -> u64 {
        self.elapsed
    }

    pub fn slow(&self) -> bool {
        self.active() && self.elapsed >= BOOT_SLOW_MS
    }

    pub fn on_output(&mut self, tail: &[String]) {
        if self.active() && boot_done(tail) {
            self.stop();
        }
    }

    pub fn tick(&mut self, now_ms: u64, tail: Option<&[String]>) -> bool {
        let Some(at) = self.started_at else { return false };
        self.elapsed = now_ms.saturating_sub(at);
        if self.elapsed >= BOOT_MAX_MS {
            self.stop();
        } else if let Some(lines) = tail {
            self.on_output(lines);
        }
        self.active()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct McpFacts {
    pub has_token: bool,
    pub called: bool,
    pub age_ms: u64,
}

pub fn mcp_missing_for(preset: &str, facts: &McpFacts) -> bool {
    matches!(preset, "claude" | "codex") && !facts.called && (!facts.has_token || facts.age_ms >= MCP_GRACE_MS)
}

pub fn mcp_missing(pane: &super::model::Pane, facts: &McpFacts) -> bool {
    pane.is_term() && pane.state == super::model::PaneState::Running && mcp_missing_for(pane.preset_now(), facts)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refit {
    Fit,
    ShrinkFirst { cols: u16, rows: u16, fit_after_ms: u64 },
}

pub fn plan_refit(current_cols: u16, proposed: Option<(u16, u16)>, normal_buffer: bool, connected: bool) -> Refit {
    match proposed {
        Some((cols, rows)) if connected && cols < current_cols && normal_buffer => Refit::ShrinkFirst { cols, rows, fit_after_ms: SHRINK_FIT_DELAY_MS },
        _ => Refit::Fit,
    }
}
