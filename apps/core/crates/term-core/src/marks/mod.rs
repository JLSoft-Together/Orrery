mod pane;
mod prompt;
mod redact;
mod text;
mod tracker;

pub use pane::{FinishedCommand, JumpTo, RunBlock, ShellMarks};
pub use prompt::{elapsed_text, output_prompt, PromptFacts};
pub use redact::{is_js_space, js_trim, redact_line, sanitize, truncate, utf16_len};
pub use term_proto::osc_parse::unescape as unescape_value;
pub use text::range_text;
pub use tracker::{CommandTracker, ShellCommand};

pub const COMMANDS_MAX: usize = 500;
pub const COMMAND_TEXT_MAX: usize = term_proto::osc::COMMAND_MAX;
pub const LONG_COMMAND_MS: u64 = 30_000;
pub const OUTPUT_PROMPT_MAX: usize = 4000;
pub const REPLAY_MS: u64 = 1500;

pub fn escape_value(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c < '\x20' || c == '\x7f' || c == '\\' || c == ';' {
            out.push_str(&format!("\\x{:02x}", c as u32));
        } else {
            out.push(c);
        }
    }
    out
}
