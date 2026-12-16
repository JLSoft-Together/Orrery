use crate::adapter::BoxFuture;
use e2e_proto::{ErrorBody, PhoneSeed, TelegramSeed, WorkspaceSeed};
use serde_json::Value;

fn unsupported(what: &str) -> BoxFuture<Result<Value, ErrorBody>> {
    let message = what.to_owned();
    Box::pin(async move { Err(ErrorBody::unsupported(message)) })
}

pub trait Ops: Send + Sync {
    fn open_link(&self, _url: String) -> BoxFuture<Result<Value, ErrorBody>> {
        unsupported("app open-link")
    }

    fn second_instance(&self, _args: Vec<String>) -> BoxFuture<Result<Value, ErrorBody>> {
        unsupported("app second-instance")
    }

    fn mcp(&self, _tool: String, _args: Value) -> BoxFuture<Result<Value, ErrorBody>> {
        unsupported("mcp")
    }

    fn seed_telegram(&self, _seed: TelegramSeed) -> BoxFuture<Result<Value, ErrorBody>> {
        unsupported("seed telegram")
    }

    fn seed_phone(&self, _seed: PhoneSeed) -> BoxFuture<Result<Value, ErrorBody>> {
        unsupported("seed phone")
    }

    fn seed_workspace(&self, _seed: WorkspaceSeed) -> BoxFuture<Result<Value, ErrorBody>> {
        unsupported("seed workspace")
    }
}

pub struct NoOps;

impl Ops for NoOps {}
