mod pump;
mod source;
#[cfg(test)]
mod pump_tests;

use std::sync::Arc;

use core_serve::{TapError, TapGuard, TrustedTap};
use core_vm::frame::FrameSink;

pub use pump::{ObserveGuard, Pump, PumpConfig, CHANNEL_CAPACITY};
pub use source::{Listener, PumpSource, VmError};
use serde_json::Value;

use crate::core::HostCore;
use crate::serve::Serve;
use crate::sync::lock;

pub struct Monitor {
    tap: TrustedTap,
}

impl Monitor {
    pub fn attach(&self, f: impl Fn(Arc<str>) + Send + Sync + 'static) -> (String, TapGuard) {
        self.tap.attach(f)
    }

    pub fn send(&self, msg: Value, reply: impl Fn(Arc<str>) + Send + Sync + 'static) -> Result<Option<String>, TapError> {
        self.tap.send(msg, reply)
    }

    pub fn snapshot(&self) -> String {
        self.tap.snapshot()
    }

    pub fn pump(&self, sink: Arc<dyn FrameSink>) -> Pump {
        Pump::start(self.tap.clone(), sink)
    }
}

impl HostCore {
    pub fn monitor(&self) -> Option<Monitor> {
        lock(&self.serve).as_ref().and_then(Serve::trusted).map(|tap| Monitor { tap })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn no_serve_means_no_monitor() {
        let (core, dir) = crate::testing::temp_core("monitor");
        assert!(core.monitor().is_none());
        assert!(core.serve_tap().is_none());
        let _ = std::fs::remove_dir_all(dir);
    }
}
