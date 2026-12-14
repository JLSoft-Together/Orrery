#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum RowStatus {
    Idle,
    Running,
    Waiting,
    Error,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TerminalRowDto {
    pub id: String,
    pub title: String,
    pub project: String,
    pub status: RowStatus,
    pub agent_count: u32,
    pub activity: String,
    pub updated_ms: u64,
    pub unread: u32,
    pub waiting: bool,
    pub cpu_pct: f32,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct AgentRowDto {
    pub id: String,
    pub terminal_id: String,
    pub name: String,
    pub status: RowStatus,
    pub tool: String,
    pub updated_ms: u64,
}

#[derive(Debug, Clone, Default, PartialEq, uniffi::Record)]
pub struct ChangesDto {
    pub upserted: Vec<TerminalRowDto>,
    pub removed: Vec<String>,
    pub agents_upserted: Vec<AgentRowDto>,
    pub agents_removed: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, uniffi::Record)]
pub struct HeaderDto {
    pub total: u32,
    pub running: u32,
    pub waiting: u32,
    pub agents: u32,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct FrameDto {
    pub rev: u64,
    pub base_rev: u64,
    pub full: bool,
    pub changes: ChangesDto,
    pub terminal_order: Option<Vec<String>>,
    pub order_changed: bool,
    pub header: Option<HeaderDto>,
    pub urgent: bool,
    pub emit_ns: u64,
    pub events: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct PumpConfig {
    pub terminals: u32,
    pub agents: u32,
    pub events_per_sec: u32,
    pub coalesce_ms: u32,
    pub heavy_threshold: u32,
    pub heavy_flush_ms: u32,
    pub hidden_flush_ms: u32,
    pub seed: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, uniffi::Record)]
pub struct PumpStats {
    pub frames: u64,
    pub events: u64,
    pub ffi_bytes: u64,
    pub callback_ns_total: u64,
    pub callback_ns_max: u64,
    pub panics_caught: u64,
    pub resyncs: u64,
    pub heavy: bool,
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum SpikeError {
    #[error("invalid: {0}")]
    Invalid(String),
    #[error("internal: {0}")]
    Internal(String),
    #[error("cancelled")]
    Cancelled,
}
