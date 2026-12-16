use super::*;

pub(super) fn emit_to(core: &Weak<HostCore>, event: &str, payload: Value) {
    if let Some(c) = core.upgrade() {
        c.emit(event, payload);
    }
}

pub(super) fn snap_done(core: &Weak<HostCore>, m: Arc<DiskMap>, done: Value) {
    let core = core.clone();
    std::thread::spawn(move || {
        if let Some(c) = core.upgrade() {
            m.snap.on_done(&c, &m, &done);
        }
    });
}

pub fn manage(core: &HostCore) {
    let data_dir = core.data_dir.clone();
    let host = DiskHost::new(core.core_bin.clone(), data_dir.clone());
    let disk_dir = data_dir.join("disk");
    let map = Arc::new(DiskMap {
        host: host.clone(),
        history: History::new(&disk_dir),
        picked: Picked::new(&disk_dir),
        data_dir,
        loaded: Mutex::new(false),
        deleting: AtomicBool::new(false),
        dupes_running: AtomicBool::new(false),
        snap: DiskSnap::new(&disk_dir),
    });
    let ev_core = core.weak();
    let ev_map = Arc::downgrade(&map);
    let exit_core = core.weak();
    let exit_map = Arc::downgrade(&map);
    host.set_handlers(
        Arc::new(move |event, payload| match event {
            "disk:progress" => emit_to(&ev_core, PROGRESS, to_progress(&payload)),
            "disk:done" => {
                let done = to_done(&payload);
                emit_to(&ev_core, DONE, done.clone());
                if let Some(m) = ev_map.upgrade() {
                    snap_done(&ev_core, m, done);
                }
            }
            "disk:dupes-progress" => emit_to(&ev_core, DUPES_PROGRESS, to_dupes_progress(&payload)),
            "disk:dupes-done" => {
                if let Some(m) = ev_map.upgrade() {
                    m.dupes_running.store(false, Ordering::SeqCst);
                }
                emit_to(&ev_core, DUPES_DONE, to_dupes_done(&payload));
            }
            _ => {}
        }),
        Arc::new(move |busy, reason| {
            let Some(m) = exit_map.upgrade() else { return };
            m.on_exit();
            if m.dupes_running.swap(false, Ordering::SeqCst) {
                if busy {
                    emit_to(&exit_core, DUPES_DONE, to_dupes_done(&json!({ "ok": false, "error": reason })));
                }
            } else if busy {
                let done = to_done(&json!({ "ok": false, "error": reason }));
                emit_to(&exit_core, DONE, done.clone());
                snap_done(&exit_core, m, done);
            }
        }),
    );
    if core.disk.map.set(map.clone()).is_err() {
        eprintln!("[disk] map already managed");
        return;
    }
    crate::disk::snap::start(core, Arc::downgrade(&map));
}

pub fn stop(core: &HostCore) {
    if let Some(m) = core.disk.map.get() {
        m.snap.stop();
        m.host.stop();
    }
}

pub(super) fn arg(args: &[Value], i: usize) -> Value {
    args.get(i).cloned().unwrap_or(Value::Null)
}

pub fn dispatch(core: &HostCore, channel: &str, args: &[Value]) -> Result<Value, String> {
    let Some(m) = core.disk.map.get().cloned() else { return Err(format!("not ported: {channel}")) };
    let a = arg(args, 0);
    Ok(match channel {
        "ccm:diskmap-volumes" => m.volumes(),
        "ccm:diskmap-status" => m.status().unwrap_or_else(|_| idle_status()),
        "ccm:diskmap-scan" => m.scan(&a),
        "ccm:diskmap-pause" => json!(m.control("pause")),
        "ccm:diskmap-resume" => json!(m.control("resume")),
        "ccm:diskmap-cancel" | "ccm:diskmap-dupes-cancel" => json!(m.control("cancel")),
        "ccm:diskmap-children" => m.children(&a),
        "ccm:diskmap-search" => m.search(&a),
        "ccm:diskmap-delete" => m.remove(core, &a),
        "ccm:diskmap-reveal" => {
            if let Some(p) = a.as_str().filter(|p| guard::is_absolute(p, Plat::host())) {
                let _ = core.ui().reveal(Path::new(p));
            }
            Value::Null
        }
        "ccm:diskmap-history" => json!(m.history.read(history_limit(&a))),
        "ccm:diskmap-fastscan" => m.fast_scan(&a),
        "ccm:diskmap-sizes" => m.sizes(&a),
        "ccm:diskmap-dupes" => m.dupes(&a, &home_of(core)),
        "ccm:diskmap-snap-list" => json!(m.snap.list()),
        "ccm:diskmap-snap-compare" => m.snap.compare(&m, &a),
        "ccm:diskmap-schedule-get" => m.snap.schedule_state(),
        "ccm:diskmap-schedule-set" => m.snap.schedule_set(core, &m, &a),
        _ => return Err(format!("not ported: {channel}")),
    })
}
