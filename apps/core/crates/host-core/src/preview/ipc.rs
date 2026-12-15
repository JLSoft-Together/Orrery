use std::sync::{Arc, Weak};

use core_desk::preview::paths::real_or_null;
use serde_json::{json, Value};

use super::host::{is_dir, pane_roots, Gate};
use super::watch::{GitDirWatcher, RootWatcher, Subs, GIT_DEBOUNCE, ROOT_DEBOUNCE};
use super::Preview;
use crate::text::preview::{access_spec, full_access_spec, grant_title};
use crate::ui::{Pick, Target};
use crate::HostCore;

pub const CHANNELS: [&str; 10] = [
    "ccm:grant-folder",
    "ccm:request-access",
    "ccm:forget-grants",
    "ccm:full-access",
    "ccm:list-files",
    "ccm:watch",
    "ccm:unwatch",
    "ccm:changes-watch",
    "ccm:changes-unwatch",
    "ccm:project-root",
];

pub struct PreviewWatch {
    roots: RootWatcher,
    git: GitDirWatcher,
    files: Subs,
    changes: Subs,
}

pub fn handles(channel: &str) -> bool {
    CHANNELS.contains(&channel)
}

fn notify_changes(core: &HostCore, root: &str) {
    let Some(p) = core.preview() else { return };
    for owner in p.watch.changes.owners_of(root) {
        if crate::remote::host::is_viewer_owner(&owner) {
            crate::remote::host::viewer_event(core, &owner, crate::remote::VEvent::Git { root: root.to_owned() });
            continue;
        }
        core.ui().emit(Target::Owner(owner), "ccm:changes-updated", json!({"root": root}));
    }
}

fn on_root_change(core: &HostCore, root: &str, changed: Vec<String>) {
    let Some(p) = core.preview() else { return };
    p.gate.files.invalidate(root);
    notify_changes(core, root);
    for owner in p.watch.files.owners_of(root) {
        if crate::remote::host::is_viewer_owner(&owner) {
            crate::remote::host::viewer_event(core, &owner, crate::remote::VEvent::Fs { root: root.to_owned(), paths: changed.clone() });
            continue;
        }
        core.ui().emit(Target::Owner(owner), "ccm:preview-changed", json!({"root": root, "tokens": super::serve::tokens_under(root), "paths": changed}));
    }
}

pub fn install(core: &Arc<HostCore>) {
    let (a, b): (Weak<HostCore>, Weak<HostCore>) = (Arc::downgrade(core), Arc::downgrade(core));
    let preview = Preview {
        gate: Gate::load(&core.data_dir),
        watch: PreviewWatch {
            roots: RootWatcher::new(
                Arc::new(move |root: &str, changed: Vec<String>| {
                    if let Some(core) = a.upgrade() {
                        on_root_change(&core, root, changed);
                    }
                }),
                ROOT_DEBOUNCE,
            ),
            git: GitDirWatcher::new(
                Arc::new(move |root: &str, _: Vec<String>| {
                    if let Some(core) = b.upgrade() {
                        notify_changes(&core, root);
                    }
                }),
                GIT_DEBOUNCE,
            ),
            files: Subs::default(),
            changes: Subs::default(),
        },
    };
    if core.preview.set(preview).is_err() {
        eprintln!("[preview] already installed");
    }
}

pub fn release(core: &HostCore, owner: &str) {
    let Some(p) = core.preview() else { return };
    let w = &p.watch;
    for root in w.files.release_all(owner) {
        w.roots.remove(&root);
    }
    for root in w.changes.release_all(owner) {
        w.roots.remove(&root);
        w.git.remove(&root);
    }
}

fn arg(args: &[Value], i: usize) -> &Value {
    args.get(i).unwrap_or(&Value::Null)
}

fn unwatch_key(root: &Value) -> Option<String> {
    let r = root.as_str()?;
    Some(real_or_null(r).unwrap_or_else(|| r.to_owned()))
}

fn pick_grant(core: &HostCore, gate: &Gate) -> Value {
    let req = Pick { title: Some(grant_title(&core.locale()).to_owned()), folder: true, multiple: false, start: None, filters: Vec::new(), create_dirs: false };
    let Some(folder) = core.ui().pick(&req).and_then(|v| v.into_iter().next()).map(|p| p.to_string_lossy().into_owned()) else { return Value::Null };
    if gate.grant_folder(&folder) {
        json!(folder)
    } else {
        Value::Null
    }
}

pub fn dispatch(core: &HostCore, owner: &str, channel: &str, args: &[Value]) -> Result<Value, String> {
    let p = core.preview().ok_or("preview gate not ready")?;
    let (gate, watch) = (&p.gate, &p.watch);
    let roots = |_fresh: bool| pane_roots(core);
    let a0 = arg(args, 0);
    Ok(match channel {
        "ccm:grant-folder" => pick_grant(core, gate),
        "ccm:request-access" => json!(gate.request_access(&roots, a0, &|folder| {
            let c = access_spec(&core.locale(), folder);
            core.ask_ok(&c.message, &c.detail, c.ok, c.cancel)
        })),
        "ccm:forget-grants" => {
            gate.grants.clear();
            json!(true)
        }
        "ccm:full-access" => json!(gate.full_access(a0, &|| {
            let c = full_access_spec(&core.locale());
            core.ask_ok(&c.message, &c.detail, c.ok, c.cancel)
        })),
        "ccm:list-files" => gate.list_dir_files(&roots, a0),
        "ccm:project-root" => gate.project_root(&roots, a0, arg(args, 1) == &Value::Bool(true)),
        "ccm:watch" => {
            let Some((real, _)) = gate.allowed(&roots, a0, false).filter(|(r, _)| is_dir(r)) else { return Ok(json!(false)) };
            if !watch.roots.add(&real) {
                return Ok(json!(false));
            }
            watch.files.hold(owner, &real);
            json!(true)
        }
        "ccm:unwatch" => match unwatch_key(a0).and_then(|k| watch.files.release_one(owner, &k)) {
            Some(held) => {
                watch.roots.remove(&held);
                json!(true)
            }
            None => json!(false),
        },
        "ccm:changes-watch" => {
            let Some(repo) = gate.repo_of(&roots, a0) else { return Ok(json!(false)) };
            if !watch.roots.add(&repo) {
                return Ok(json!(false));
            }
            watch.git.add(&repo);
            watch.changes.hold(owner, &repo);
            json!(true)
        }
        "ccm:changes-unwatch" => match unwatch_key(a0).and_then(|k| watch.changes.release_one(owner, &k)) {
            Some(held) => {
                watch.roots.remove(&held);
                watch.git.remove(&held);
                json!(true)
            }
            None => json!(false),
        },
        _ => return Err(format!("not ported: {channel}")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preview_channels_are_not_desk_channels() {
        let dir = std::env::temp_dir().join(format!("orrery-preview-ipc-{}", std::process::id()));
        let desk = crate::desk_wire::boot(&crate::desk_wire::env_for(&dir, "1.0.0")).channels();
        for c in CHANNELS {
            assert!(!desk.iter().any(|d| d == c), "{c}");
            assert!(handles(c));
        }
        assert!(!handles("ccm:list-dir"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
