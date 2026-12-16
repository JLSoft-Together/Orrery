use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(uniffi::Object)]
pub struct CancelToken {
    flag: AtomicBool,
}

impl CancelToken {
    pub fn flag(&self) -> bool {
        self.flag.load(Ordering::Acquire)
    }
}

#[uniffi::export]
impl CancelToken {
    #[uniffi::constructor]
    pub fn new() -> Arc<CancelToken> {
        Arc::new(CancelToken { flag: AtomicBool::new(false) })
    }

    pub fn cancel(&self) {
        self.flag.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.flag()
    }
}
