use crate::adapter::Adapter;
use crate::config::Config;
use crate::mask::mask_value;
use e2e_proto::{
    app_ext, check_phone_link, seed_phone, seed_telegram, seed_workspace, validate, AppExt, Cmd, ErrorBody, Reply, Request,
};
use serde_json::{json, Value};

fn hello(cfg: &Config, adapter: &dyn Adapter) -> Value {
    let info = adapter.info();
    json!({
        "app": info.app,
        "version": info.version,
        "os": info.os,
        "build": info.build,
        "proto": e2e_proto::PROTO_VERSION,
        "dataDir": cfg.data_dir.display().to_string(),
        "sandbox": true,
    })
}

fn gate(cfg: &Config, adapter: &dyn Adapter, cmd: &Cmd) -> Result<(), ErrorBody> {
    if let Cmd::Key { os: true, .. } = cmd {
        if !cfg.allow_os_input {
            return Err(ErrorBody::forbidden("os input needs --os-input"));
        }
    }
    if cmd.sends_input() && !cfg.allow_agent_input && adapter.targets_agent_pane(cmd) {
        return Err(ErrorBody::forbidden("input into agent pane is not allowed"));
    }
    Ok(())
}

async fn shared(adapter: &dyn Adapter, cmd: &Cmd) -> Option<Result<Value, ErrorBody>> {
    let ops = adapter.ops();
    match cmd {
        Cmd::Mcp { tool, args } => Some(ops.mcp(tool.clone(), args.clone()).await),
        Cmd::Seed { fixture, args } => match fixture.as_str() {
            "telegram" => Some(match seed_telegram(args) {
                Ok(s) => ops.seed_telegram(s).await,
                Err(e) => Err(e),
            }),
            "phone" => Some(match seed_phone(args) {
                Ok(s) => ops.seed_phone(s).await.and_then(|v| check_phone_link(&v).map(|()| v)),
                Err(e) => Err(e),
            }),
            "workspace" => Some(match seed_workspace(args) {
                Ok(s) => ops.seed_workspace(s).await,
                Err(e) => Err(e),
            }),
            _ => None,
        },
        _ => None,
    }
}

async fn app_ext_reply(id: u64, adapter: &dyn Adapter, ext: Result<AppExt, ErrorBody>) -> Reply {
    let ops = adapter.ops();
    let out = match ext {
        Ok(AppExt::OpenLink { url }) => ops.open_link(url).await,
        Ok(AppExt::SecondInstance { args }) => ops.second_instance(args).await,
        Err(e) => Err(e),
    };
    match out {
        Ok(v) => Reply::ok(id, v),
        Err(e) => Reply::err(id, e),
    }
}

pub async fn dispatch(cfg: &Config, adapter: &dyn Adapter, text: &str) -> Reply {
    if let Ok(raw) = serde_json::from_str::<Value>(text) {
        let is_app = raw.get("cmd").and_then(Value::as_str) == Some("app");
        if let (true, Some(id), Some(ext)) = (is_app, raw.get("id").and_then(Value::as_u64), app_ext(&raw)) {
            return app_ext_reply(id, adapter, ext).await;
        }
    }
    let req = match Request::parse(text) {
        Ok(r) => r,
        Err((id, e)) => return Reply::err(id.unwrap_or(0), e),
    };
    let Request { id, cmd } = req;
    if let Err(e) = validate(&cmd).and_then(|()| gate(cfg, adapter, &cmd)) {
        return Reply::err(id, e);
    }
    if matches!(cmd, Cmd::Hello { .. }) {
        return Reply::ok(id, hello(cfg, adapter));
    }
    let mask = cmd.masks_result();
    let out = match shared(adapter, &cmd).await {
        Some(r) => r,
        None => adapter.handle(cmd).await,
    };
    match out {
        Ok(mut v) => {
            if mask {
                mask_value(&mut v);
            }
            Reply::ok(id, v)
        }
        Err(e) => Reply::err(id, e),
    }
}
