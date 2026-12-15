pub mod access;
pub mod files;
pub mod grants;
pub mod host;
pub mod ipc;
pub mod serve;
pub mod watch;

pub use host::Gate;
pub use ipc::PreviewWatch;

pub struct Preview {
    pub gate: Gate,
    pub watch: PreviewWatch,
}
