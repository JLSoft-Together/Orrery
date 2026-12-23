use core_serve::{ToastLocale, ToastText};

use super::text::text;
use crate::core::HostCore;

pub const COMMAND_MAX: usize = 80;

pub fn one_line(command: &str) -> String {
    let flat: String = command.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).collect();
    let masked = crate::remote::push_content::mask_text(&flat);
    if masked.chars().count() <= COMMAND_MAX {
        return masked;
    }
    format!("{}…", masked.chars().take(COMMAND_MAX - 1).collect::<String>())
}

pub fn title(core: &HostCore, command: &str, code: i64, ms: u64) -> String {
    let locale = core.locale();
    if core.services().share_on() {
        return text(&locale).hidden_toast.to_owned();
    }
    let lang = if locale.starts_with("vi") { ToastLocale::Vi } else { ToastLocale::En };
    ToastText(lang).shell_title(code, ms, &one_line(command))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::temp_core;

    #[test]
    fn the_command_is_one_masked_line_of_at_most_80_characters() {
        assert_eq!(one_line("npm run \\\n  build"), "npm run \\ build");
        let secret = format!("curl -H 'Authorization: Bearer {}' https://x.dev", "sk-ant-api03-".to_owned() + &"aB3".repeat(12));
        let shown = one_line(&secret);
        assert!(shown.starts_with("curl") && !shown.contains("aB3aB3"), "{shown}");
        assert!(!one_line("API_KEY=hunter2hunter2 ./deploy.sh").contains("hunter2"));
        let long = one_line(&"word ".repeat(60));
        assert_eq!((long.chars().count(), long.ends_with('…')), (COMMAND_MAX, true));
    }

    #[test]
    fn the_title_has_the_result_the_exit_code_and_the_time_and_share_mode_hides_it() {
        let (core, dir) = temp_core("shell-notice");
        let got = title(&core, "cargo test", 101, 75_000);
        assert!(got.contains("exit 101") && got.contains("15 ") && got.ends_with(": cargo test"), "{got}");
        core.services().set_share(true);
        assert_eq!(title(&core, "cargo test", 0, 1000), text(&core.locale()).hidden_toast);
        let _ = std::fs::remove_dir_all(dir);
    }
}
