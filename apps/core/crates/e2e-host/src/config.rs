use std::path::PathBuf;

pub const SANDBOX_MARKER: &str = ".orrery-e2e-sandbox";

#[derive(Debug, Clone)]
pub struct Config {
    pub token: String,
    pub data_dir: PathBuf,
    pub temp_root: PathBuf,
    pub port: u16,
    pub allow_agent_input: bool,
    pub allow_os_input: bool,
}

impl Config {
    pub fn new(token: impl Into<String>, data_dir: impl Into<PathBuf>) -> Config {
        Config {
            token: token.into(),
            data_dir: data_dir.into(),
            temp_root: std::env::temp_dir(),
            port: 0,
            allow_agent_input: false,
            allow_os_input: false,
        }
    }
}
