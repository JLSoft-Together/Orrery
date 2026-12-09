uniffi::setup_scaffolding!();

pub mod asyncx;
pub mod clock;
pub mod dto;
pub mod fakevm;
pub mod pump;

use std::panic::{AssertUnwindSafe, UnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::Ordering;

pub use dto::*;
pub use pump::{VmHandleFfi, VmObserver};

use asyncx::{Sleep, SleepOutcome};
use fakevm::FakeVm;

pub fn guard<T>(f: impl FnOnce() -> Result<T, SpikeError> + UnwindSafe) -> Result<T, SpikeError> {
    catch_unwind(f).unwrap_or_else(|p| Err(SpikeError::Internal(panic_text(&p))))
}

fn panic_text(p: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else {
        "panic".to_string()
    }
}

pub fn frame_bytes(frame: &FrameDto) -> u64 {
    let mut buf = Vec::with_capacity(4096);
    <FrameDto as uniffi::Lower<crate::UniFfiTag>>::write(frame.clone(), &mut buf);
    buf.len() as u64
}

#[uniffi::export]
pub fn now_uptime_ns() -> u64 {
    clock::now_ns()
}

#[uniffi::export]
pub fn default_config() -> PumpConfig {
    PumpConfig {
        terminals: 300,
        agents: 50,
        events_per_sec: 200,
        coalesce_ms: 16,
        heavy_threshold: 1000,
        heavy_flush_ms: 300,
        hidden_flush_ms: 1000,
        seed: 0x5eed_0006,
    }
}

#[uniffi::export]
pub fn make_frame(rows: u32, rev: u64) -> FrameDto {
    FakeVm::frame_of_rows(rows, rev, clock::now_ns())
}

#[uniffi::export]
pub fn frame_ffi_bytes(rows: u32) -> u64 {
    frame_bytes(&FakeVm::frame_of_rows(rows, 1, 0))
}

#[uniffi::export]
pub fn build_frame_ns(rows: u32, iters: u32) -> u64 {
    let n = iters.max(1);
    let t0 = clock::now_ns();
    for i in 0..n {
        std::hint::black_box(FakeVm::frame_of_rows(rows, i as u64, 0));
    }
    (clock::now_ns() - t0) / n as u64
}

#[uniffi::export]
pub fn panic_raw(msg: String) -> Result<u32, SpikeError> {
    if msg.is_empty() {
        return Ok(0);
    }
    panic!("{msg}");
}

#[uniffi::export]
pub fn panic_guarded(msg: String) -> Result<u32, SpikeError> {
    guard(AssertUnwindSafe(move || {
        if msg.is_empty() {
            return Ok(1);
        }
        panic!("{msg}");
    }))
}

#[uniffi::export]
pub async fn panic_async(msg: String) -> Result<u32, SpikeError> {
    if msg.is_empty() {
        return Ok(2);
    }
    panic!("{msg}");
}

#[derive(uniffi::Object, Default)]
pub struct CancelToken {
    shared: Arc<asyncx::Shared>,
}

#[uniffi::export]
impl CancelToken {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(CancelToken::default())
    }

    pub fn cancel(&self) {
        self.shared.cancel();
    }
}

#[uniffi::export]
pub async fn sleep_ms(ms: u64) -> Result<u64, SpikeError> {
    let t0 = clock::now_ns();
    match Sleep::new(ms, Arc::new(asyncx::Shared::default())).await {
        SleepOutcome::Elapsed => Ok(clock::now_ns() - t0),
        SleepOutcome::Cancelled => Err(SpikeError::Cancelled),
    }
}

#[uniffi::export]
pub async fn sleep_with_token(ms: u64, token: Arc<CancelToken>) -> Result<u64, SpikeError> {
    let t0 = clock::now_ns();
    match Sleep::new(ms, token.shared.clone()).await {
        SleepOutcome::Elapsed => Ok(clock::now_ns() - t0),
        SleepOutcome::Cancelled => Err(SpikeError::Cancelled),
    }
}

#[derive(Debug, Clone, Copy, uniffi::Record)]
pub struct SleepProbe {
    pub started: u64,
    pub dropped: u64,
    pub completed: u64,
    pub last_drop_ns: u64,
}

#[uniffi::export]
pub fn sleep_probe() -> SleepProbe {
    SleepProbe {
        started: asyncx::SLEEP_STARTED.load(Ordering::Acquire),
        dropped: asyncx::SLEEP_DROPPED.load(Ordering::Acquire),
        completed: asyncx::SLEEP_COMPLETED.load(Ordering::Acquire),
        last_drop_ns: asyncx::LAST_DROP_NS.load(Ordering::Acquire),
    }
}

#[cfg(test)]
mod tests;
