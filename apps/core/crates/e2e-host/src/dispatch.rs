use crate::adapter::Adapter;
use crate::config::Config;
use crate::mask::mask_value;
use e2e_proto::{validate, Cmd, ErrorBody, Reply, Request};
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

pub async fn dispatch(cfg: &Config, adapter: &dyn Adapter, text: &str) -> Reply {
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
    match adapter.handle(cmd).await {
        Ok(mut v) => {
            if mask {
                mask_value(&mut v);
            }
            Reply::ok(id, v)
        }
        Err(e) => Reply::err(id, e),
    }
}
