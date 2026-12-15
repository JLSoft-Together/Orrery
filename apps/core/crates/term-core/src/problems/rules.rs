use regex::Regex;
use std::sync::LazyLock;

fn re(p: &str) -> Regex {
    Regex::new(p).unwrap()
}

pub static ANSI: LazyLock<Regex> = LazyLock::new(|| re(r"\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)"));
pub static PROMPT: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:PS [A-Za-z]:[\\/][^>]*> |[\w.-]+@[\w.-]+[:\s].*?[$#%] |[A-Za-z]:\\[^>]*>\S)"));
pub static BAD_FILE: LazyLock<Regex> = LazyLock::new(|| re(r#"["'<>|`]"#));
pub static NODE_MODULES: LazyLock<Regex> = LazyLock::new(|| re(r"[\\/]node_modules[\\/]"));
pub static FRAME: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s+at (?:(.+?) \()?((?:file:///?)?(?:[A-Za-z]:)?[^():]+?):([0-9]+):([0-9]+)\)?$"));
pub static TSC_PAREN: LazyLock<Regex> = LazyLock::new(|| re(r"^(.+?)\(([0-9]+),([0-9]+)\): (error|warning) (TS[0-9]+: .*)$"));
pub static TSC_PRETTY: LazyLock<Regex> = LazyLock::new(|| re(r"^(.+?):([0-9]+):([0-9]+) - (error|warning) (TS[0-9]+: .*)$"));
pub static DART_DASH: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*(error|warning|info)\s+-\s+(.+?):([0-9]+):([0-9]+)\s+-\s+(.+?)(?:\s+-\s+(\w+))?$"));
pub static DART_BULLET: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*(error|warning|info)\s+•\s+(.+?)\s+•\s+(.+?):([0-9]+):([0-9]+)\s+•\s+(\S+)$"));
pub static KOTLIN_URL: LazyLock<Regex> = LazyLock::new(|| re(r"^([ew]): (file://\S+?|[A-Za-z]:[\\/]\S+?|/\S+?):([0-9]+):([0-9]+) (.*)$"));
pub static KOTLIN_PAREN: LazyLock<Regex> = LazyLock::new(|| re(r"^([ew]): (.+?): \(([0-9]+), ([0-9]+)\): (.*)$"));
pub static GCC: LazyLock<Regex> =
    LazyLock::new(|| re(r"^((?:[A-Za-z]:)?[^\s:][^:]*?):([0-9]+):([0-9]+):\s*(error|warning|fatal error):\s*(.+)$"));
pub static PYTEST: LazyLock<Regex> = LazyLock::new(|| re(r"^(\S+?\.py):([0-9]+): (\w*(?:Error|Exception|Failed|Failure)\b.*)$"));
pub static VITEST: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*❯\s+(\S+?):([0-9]+):([0-9]+)$"));
pub static ESLINT_FILE: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:[A-Za-z]:[\\/]|/)\S.*\.\w+$"));
pub static ESLINT_ROW: LazyLock<Regex> = LazyLock::new(|| re(r"^\s+([0-9]+):([0-9]+)\s+(error|warning)\s+(.+?)(?:\s{2,}\S+)?$"));
pub static ERROR_LINE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*(?:Uncaught )?((?:[A-Z]\w*)?(?:Error|Exception)(?:\s*\[[^\]]*\])?:\s*.+)$"));
