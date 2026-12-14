use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use crate::clock::now_ns;

pub static SLEEP_STARTED: AtomicU64 = AtomicU64::new(0);
pub static SLEEP_DROPPED: AtomicU64 = AtomicU64::new(0);
pub static SLEEP_COMPLETED: AtomicU64 = AtomicU64::new(0);
pub static LAST_DROP_NS: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
struct State {
    done: bool,
    cancelled: bool,
    waker: Option<Waker>,
}

#[derive(Default)]
pub struct Shared {
    state: Mutex<State>,
    cv: Condvar,
}

fn lock(m: &Mutex<State>) -> MutexGuard<'_, State> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

impl Shared {
    pub fn cancel(&self) {
        let waker = {
            let mut s = lock(&self.state);
            s.cancelled = true;
            s.waker.take()
        };
        self.cv.notify_all();
        if let Some(w) = waker {
            w.wake();
        }
    }
}

pub enum SleepOutcome {
    Elapsed,
    Cancelled,
}

pub struct Sleep {
    shared: Arc<Shared>,
    dur: Duration,
    spawned: bool,
    finished: bool,
}

impl Sleep {
    pub fn new(ms: u64, shared: Arc<Shared>) -> Self {
        SLEEP_STARTED.fetch_add(1, Ordering::AcqRel);
        Sleep { shared, dur: Duration::from_millis(ms), spawned: false, finished: false }
    }
}

impl Future for Sleep {
    type Output = SleepOutcome;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<SleepOutcome> {
        let shared = self.shared.clone();
        let ready = {
            let mut s = lock(&shared.state);
            if s.cancelled {
                Some(SleepOutcome::Cancelled)
            } else if s.done {
                Some(SleepOutcome::Elapsed)
            } else {
                s.waker = Some(cx.waker().clone());
                None
            }
        };
        if let Some(out) = ready {
            self.finished = true;
            if matches!(out, SleepOutcome::Elapsed) {
                SLEEP_COMPLETED.fetch_add(1, Ordering::AcqRel);
            }
            return Poll::Ready(out);
        }
        if !self.spawned {
            self.spawned = true;
            let dur = self.dur;
            let spawned = std::thread::Builder::new().name("s6-sleep".into()).spawn(move || {
                let guard = lock(&shared.state);
                let (mut s, _) = shared
                    .cv
                    .wait_timeout_while(guard, dur, |s| !s.cancelled)
                    .unwrap_or_else(|p| p.into_inner());
                if s.cancelled {
                    return;
                }
                s.done = true;
                let w = s.waker.take();
                drop(s);
                if let Some(w) = w {
                    w.wake();
                }
            });
            if spawned.is_err() {
                self.finished = true;
                return Poll::Ready(SleepOutcome::Cancelled);
            }
        }
        Poll::Pending
    }
}

impl Drop for Sleep {
    fn drop(&mut self) {
        if !self.finished {
            LAST_DROP_NS.store(now_ns(), Ordering::Release);
            SLEEP_DROPPED.fetch_add(1, Ordering::AcqRel);
        }
        let mut s = lock(&self.shared.state);
        s.cancelled = true;
        drop(s);
        self.shared.cv.notify_all();
    }
}
