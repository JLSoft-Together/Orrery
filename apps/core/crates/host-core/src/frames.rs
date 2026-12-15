use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

use crate::sync::lock;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Frame {
    pub rev: u64,
    pub full: bool,
    pub terminals: Vec<String>,
}

pub type FrameSink = Box<dyn Fn(Frame) + Send + Sync>;

#[derive(Default)]
pub struct VmHandle {
    rev: AtomicU64,
    focused: AtomicBool,
    visible: AtomicBool,
    sink: Mutex<Option<FrameSink>>,
}

impl VmHandle {
    pub fn new() -> VmHandle {
        VmHandle::default()
    }

    pub fn start(&self, sink: FrameSink) {
        let frame = Frame { rev: self.rev.fetch_add(1, Ordering::SeqCst), full: true, terminals: Vec::new() };
        sink(frame);
        *lock(&self.sink) = Some(sink);
    }

    pub fn stop(&self) {
        lock(&self.sink).take();
    }

    pub fn set_focus(&self, on: bool) {
        self.focused.store(on, Ordering::SeqCst);
    }

    pub fn set_visible(&self, on: bool) {
        self.visible.store(on, Ordering::SeqCst);
    }

    pub fn focused(&self) -> bool {
        self.focused.load(Ordering::SeqCst)
    }

    pub fn visible(&self) -> bool {
        self.visible.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn start_sends_one_empty_full_frame() {
        let vm = VmHandle::new();
        let got = Arc::new(Mutex::new(Vec::new()));
        let seen = got.clone();
        vm.start(Box::new(move |f| lock(&seen).push(f)));
        assert_eq!(*lock(&got), vec![Frame { rev: 0, full: true, terminals: Vec::new() }]);
        vm.set_focus(true);
        vm.set_visible(true);
        assert!(vm.focused() && vm.visible());
        vm.stop();
        assert!(lock(&vm.sink).is_none());
    }
}
