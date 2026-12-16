use super::exec::{Ctx, root_handle};
use crate::vm::model::VmModel;
use crate::vm::status::Status;
use crate::vm::tree::session_status;
use e2e_proto::{ErrorBody, ErrorCode, WorkspaceSeed};
use gpui::App;
use serde_json::{Value, json};

pub fn waiting_session(vm: &VmModel) -> Option<String> {
    let peers = vm.peers.iter().flat_map(|p| p.state.terminals.iter());
    vm.state.terminals.iter().chain(peers).find(|t| session_status(t) == Status::Waiting).map(|t| t.id.clone())
}

pub fn workspace(ctx: &Ctx, seed: WorkspaceSeed, cx: &mut App) -> Result<Value, ErrorBody> {
    if seed.menu.is_some() {
        return Err(ErrorBody::unsupported("seed workspace menu: no click menu hook on the Windows adapter"));
    }
    let handle = root_handle(ctx)?;
    let shells = seed.panes.unwrap_or(0) + u32::from(seed.add_pane);
    let gone = || ErrorBody::new(ErrorCode::NotFound, "main window is gone");
    handle
        .update(cx, |root, window, cx| {
            let waiting = if seed.waiting {
                Some(waiting_session(root.vm().read(cx)).ok_or_else(|| ErrorBody::unsupported("no waiting session in the VM to open"))?)
            } else {
                None
            };
            let ws = root.workspace().clone();
            let mut ids: Vec<String> = Vec::new();
            ws.update(cx, |w, cx| {
                if let Some(id) = &waiting {
                    w.open_session(id, window, cx);
                    ids.push(id.clone());
                }
                for _ in 0..shells {
                    w.new_shell(window, cx);
                    if let Some(t) = w.layout().active_tab() {
                        ids.push(format!("tab-{}", t.id.0));
                    }
                }
            });
            Ok(json!({"panes": ids}))
        })
        .map_err(|_| gone())?
}
