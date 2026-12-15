use serde::Serialize;

pub const REMOTE_ADVANCED_ROWS: [&str; 7] = ["remoteInstall", "remoteRelay", "remotePush", "remoteBlocked", "remoteTrusted", "remoteAccess", "remoteLog"];
pub const FLASH_TRIES: u32 = 25;
pub const FLASH_EVERY_MS: u32 = 40;
pub const FLASH_MS: u32 = 1400;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FlashFolds {
    pub notify_more: bool,
    pub general_more: bool,
    pub remote_more: bool,
    pub reminders_more: bool,
}

pub fn flash_folds(id: &str) -> FlashFolds {
    FlashFolds {
        notify_more: matches!(id, "disk" | "phone"),
        general_more: id == "office",
        remote_more: REMOTE_ADVANCED_ROWS.contains(&id),
        reminders_more: matches!(id, "break" | "stuck" | "contextWarn" | "budget"),
    }
}
