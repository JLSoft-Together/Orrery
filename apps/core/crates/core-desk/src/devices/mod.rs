pub mod adb;
pub mod adb_io;
pub mod appdata;
pub mod appdata_io;
pub mod appdata_parse;
pub mod appdata_tar;
pub mod avd;
pub mod devfs;
pub mod emulators;
pub mod files;
pub mod history;
pub mod install;
#[cfg(test)]
mod install_tests;
pub mod ipc;
pub mod ipc_ext;
pub mod manager;
pub mod manifest;
pub mod parse;
pub mod perf;
pub mod prefs;
pub mod qa_actions;
#[cfg(test)]
mod qa_actions_tests;
pub mod qr;
pub mod recorder;
pub mod sqlguard;
pub mod sqlwal;
pub mod toggles;
pub mod uidump;
pub mod ui_tester;
pub mod variants;
#[cfg(test)]
mod variants_tests;
