use std::sync::{Arc, Mutex};

use host_core::facade::MonitorGuard;

#[uniffi::export(with_foreign)]
pub trait MonitorObserver: Send + Sync {
    fn on_message(&self, json: String);
}

#[derive(uniffi::Object)]
pub struct MonitorTapFfi {
    snapshot: String,
    guard: Mutex<Option<MonitorGuard>>,
}

impl MonitorTapFfi {
    pub fn new(snapshot: String, guard: MonitorGuard) -> MonitorTapFfi {
        MonitorTapFfi { snapshot, guard: Mutex::new(Some(guard)) }
    }
}

#[uniffi::export]
impl MonitorTapFfi {
    pub fn snapshot(&self) -> String {
        self.snapshot.clone()
    }

    pub fn close(&self) {
        let taken = self.guard.lock().unwrap_or_else(|e| e.into_inner()).take();
        drop(taken);
    }

    pub fn is_open(&self) -> bool {
        self.guard.lock().unwrap_or_else(|e| e.into_inner()).is_some()
    }
}

pub fn forward(observer: Arc<dyn MonitorObserver>) -> impl Fn(Arc<str>) + Send + Sync + 'static {
    move |msg: Arc<str>| observer.on_message(msg.to_string())
}
