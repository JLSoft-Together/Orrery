use crate::ops::{NoOps, Ops};
use e2e_proto::{Cmd, ErrorBody};
use serde_json::Value;
use std::future::Future;
use std::pin::Pin;

pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;

#[derive(Debug, Clone)]
pub struct AppInfo {
    pub app: String,
    pub version: String,
    pub os: String,
    pub build: String,
}

pub trait Adapter: Send + Sync + 'static {
    fn info(&self) -> AppInfo;

    fn targets_agent_pane(&self, _cmd: &Cmd) -> bool {
        false
    }

    fn ops(&self) -> &dyn Ops {
        &NoOps
    }

    fn handle(&self, cmd: Cmd) -> BoxFuture<Result<Value, ErrorBody>>;
}
