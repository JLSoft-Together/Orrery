pub mod backup;
pub mod bug_report;
mod entries_data;
pub mod error_log;
pub mod flash;
pub mod lock;
pub mod registry;
pub mod search;
pub mod setup;
pub mod tour;

pub use bug_report::{diff_crashes, format_bytes, group_items, is_noise, over_limit, read_seen, total_bytes, write_seen, BugReportItem, CrashDiff, ItemGroup, UiErrorGate};
pub use error_log::{stack_lines, ErrorEntry, ErrorLog};
pub use flash::{flash_folds, FlashFolds};
pub use lock::{locked_pages, page_lock, PageLock};
pub use registry::{entries, is_settings_page, load_page, next_entries, page_available, page_visible, resolve_page, take_legacy_reminders, SettingsEntry, SettingsEnv, NOTIFY_ROWS, SETTINGS_PAGES};
pub use search::{search_settings, settings_fold, SettingsHit};
pub use setup::{pending_setup, SetupItemState};
pub use tour::{can_offer_whats_new, tour, tour_for, WhatsNewGate};

#[cfg(test)]
mod tests;
