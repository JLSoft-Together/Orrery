mod data;
mod page_general;
mod page_more;
mod page_notify;
mod page_remote;
mod page_workspace;
mod pages;
mod pair_qr;
mod search;
mod view;

pub use data::{Then, page_channels};
pub use page_more::{PICK_AUTO, account_group};
pub use page_notify::{TeleStep, tele_steps};
pub use page_remote::{Paired, paired};
pub use page_workspace::prompt_rows;
pub use pages::{AboutInfo, SettingsPage, ShortcutItem};
pub use pair_qr::PhonePairSheet;
pub use view::{SettingsView, apply_locale, apply_theme, locale_id, step_term_size};
