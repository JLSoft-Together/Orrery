use std::sync::{Arc, Weak};

use serde_json::Value;

use crate::core::HostCore;
use crate::desk_wire::{EmitHook, RUN_EVENT};
use crate::episodes::EpisodeHooks;

pub fn remote_hook(core: &Arc<HostCore>) -> EmitHook {
    let weak = Arc::downgrade(core);
    Arc::new(move |event, payload| {
        let Some(core) = weak.upgrade() else { return };
        if event == core_desk::prompts::CHANGED {
            crate::remote::host::prompts_changed(&core, payload);
        }
        if event == RUN_EVENT {
            crate::remote::host::run_event(&core, payload);
        }
    })
}

fn is_busy(msg: &Value) -> bool {
    msg.get("type").and_then(Value::as_str) == Some("busy")
}

fn report_disk_alert(core: &Weak<HostCore>) {
    let Some(core) = core.upgrade() else { return };
    let Some(map) = core.disk_map() else { return };
    let spawned = std::thread::Builder::new().name("disk-alert-report".into()).spawn(move || map.snap.on_alert(&core, &map));
    if let Err(e) = spawned {
        eprintln!("[host] disk alert report: {e}");
    }
}

fn episode_hooks(core: &Arc<HostCore>) -> EpisodeHooks {
    let (busy, remote, disk) = (Arc::downgrade(core), Arc::downgrade(core), Arc::downgrade(core));
    EpisodeHooks {
        host_message: Box::new(move |msg| {
            if let Some(core) = busy.upgrade().filter(|_| is_busy(msg)) {
                crate::power::busy(&core, msg);
            }
        }),
        telegram: Box::new(move |msg| {
            if let Some(core) = remote.upgrade() {
                crate::remote::host::note_episode(&core, msg);
            }
        }),
        disk_alert: Box::new(move || report_disk_alert(&disk)),
    }
}

pub fn start(core: &Arc<HostCore>) {
    crate::disk::start(core);
    core.boot_run();
    crate::episodes::start(core, episode_hooks(core));
    crate::power::watch(core);
    let weak = Arc::downgrade(core);
    core.before_stop(move || {
        if let Some(core) = weak.upgrade() {
            crate::power::dispose(&core);
            crate::disk::stop(&core);
        }
    });
}
