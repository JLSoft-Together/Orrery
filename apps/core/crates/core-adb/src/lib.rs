mod api;
mod blocking;
pub mod client;
pub mod deploy;
mod error;
pub mod fake;
pub mod fake_adb;
pub mod msg;
pub mod proto;
pub mod reply;
pub mod ui;
pub mod wire;

pub use blocking::{AgentPool, DeviceAgent};
pub use client::{AgentClient, DEFAULT_TIMEOUT};
pub use error::{AdbError, AgentError};
pub use msg::{DisplayPowerMode, FrameFormat, KeyAction, Req, TextVia, TouchAction, UI_INTERACTIVE_ONLY, UI_VISIBLE_ONLY, UiQuery};
pub use proto::{ErrorCode, ProtoError};
pub use reply::{CAP_CLIPBOARD, CAP_FRAME, CAP_INPUT, CAP_SHELL, CAP_UI, FrameReply, HelloInfo, Reply, ShellReply, UiTreeReply};
pub use ui::UiNode;
pub use wire::AdbServer;

pub const DEX: &[u8] = include_bytes!("../assets/orrery-agent.dex");
pub const DEX_SHA: &str = include_str!("../assets/orrery-agent.dex.sha256").trim_ascii();
pub const SOCKET: &str = "orrery_agent_v1";
pub const SERVICE: &str = "localabstract:orrery_agent_v1";
pub const MAIN_CLASS: &str = "dev.orrery.agent.Main";
pub const REMOTE_DEX: &str = "/data/local/tmp/orrery-agent.dex";
pub const REMOTE_TOKEN: &str = "/data/local/tmp/orrery-agent.token";

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};

    #[test]
    fn bundled_dex_matches_recorded_sha() {
        let sha: String = Sha256::digest(super::DEX).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(super::DEX_SHA, sha);
        assert!(super::DEX.starts_with(b"dex\n"));
    }

    fn java(name: &str) -> String {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../device-agent/src/dev/orrery/agent");
        std::fs::read_to_string(dir.join(name)).unwrap()
    }

    #[test]
    fn secure_windows_are_never_captured() {
        assert!(java("FrameDisplay.java").contains("create.invoke(null, name, false)"));
        for file in ["FrameDisplay.java", "FrameShot.java", "FrameUiShot.java", "FrameReader.java", "FrameHandler.java"] {
            let src = java(file).to_lowercase();
            assert!(!src.contains("capturesecure") && !src.contains("secure = "), "{file}");
        }
    }

    #[test]
    fn the_agent_reads_its_token_from_a_private_file() {
        let main = java("Main.java");
        assert!(!main.contains("--token") && main.contains("TokenFile.loadOrCreate()"));
        let file = java("TokenFile.java");
        assert!(file.contains(&format!("\"{}\"", super::REMOTE_TOKEN)));
        assert!(file.contains("MODE = 0600;") && file.contains("Os.fchmod(fd, MODE)"));
    }

    #[test]
    fn names_match_java_agent() {
        let main = java("Main.java");
        assert!(main.contains(&format!("\"{}\"", super::SOCKET)));
        assert!(main.contains("package dev.orrery.agent;"));
        assert_eq!(super::SERVICE, format!("localabstract:{}", super::SOCKET));
    }
}
