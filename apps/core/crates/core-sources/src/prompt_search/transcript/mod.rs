mod extract;
mod files;
mod lines;
mod run;
mod snippet;

#[cfg(test)]
mod tests;

pub use extract::{Hit, Scanner};
pub use files::{list_codex, list_files, TsFile};
pub use lines::each_line;
pub use run::{scan_file, SessionHits, TranscriptSearcher, TsDeps, TsRequest};
pub use snippet::{snippet_lines, window_of};

pub const TS_MAX_SESSIONS: usize = 40;
pub const TS_MAX_HITS: usize = 80;
pub const TS_PER_SESSION: usize = 3;
pub const TS_BUDGET_MS: f64 = 1500.0;
pub const TS_PROGRESS_MS: f64 = 120.0;
pub const TS_LINE_MAX: usize = 160;
pub const TS_FILES_MAX: usize = 5000;
pub const TS_TEXT_WINDOW: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Text,
    Tool,
    File,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::Tool => "tool",
            Kind::File => "file",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TsAgent {
    Claude,
    Codex,
}

impl TsAgent {
    pub fn as_str(self) -> &'static str {
        match self {
            TsAgent::Claude => "claude",
            TsAgent::Codex => "codex",
        }
    }
}
