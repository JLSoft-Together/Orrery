use crate::js::js_space;

pub const BOOT_MAX_MS: u64 = 30_000;
pub const BOOT_SLOW_MS: u64 = 3_000;

pub fn boot_done(lines: &[String]) -> bool {
    lines.iter().any(|l| l.chars().any(|c| !js_space(c) && c != '\u{2800}'))
}

pub fn should_boot(spawn_preset: Option<&str>) -> bool {
    spawn_preset.is_some_and(|p| p != "shell")
}
