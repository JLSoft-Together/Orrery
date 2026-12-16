#[cfg(all(feature = "e2e", orrery_release_channel))]
compile_error!("feature e2e is forbidden when ORRERY_CHANNEL is preview or stable");

pub mod app;
pub mod boot;
#[cfg(feature = "e2e")]
pub mod e2e;
pub mod features;
pub mod host;
pub mod os;
pub mod term;
pub mod ui;
pub mod vm;
pub mod window;
