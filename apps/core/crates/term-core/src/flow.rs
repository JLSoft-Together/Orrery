use std::ops::Deref;
use std::sync::Arc;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio_tungstenite::tungstenite::Bytes;

pub const INPUT_CHUNK: usize = 64 * 1024;
pub const INPUT_PENDING_MAX: usize = 2 * 1024 * 1024;
pub const OUTPUT_QUEUE_MAX: usize = 4 * 1024 * 1024;

pub struct Chunk {
    data: Bytes,
    permit: Option<OwnedSemaphorePermit>,
}

impl Chunk {
    pub fn plain(data: &'static [u8]) -> Chunk {
        Chunk { data: Bytes::from_static(data), permit: None }
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.data
    }

    pub fn is_gated(&self) -> bool {
        self.permit.is_some()
    }
}

impl Deref for Chunk {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.data
    }
}

impl std::fmt::Debug for Chunk {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Chunk({} bytes)", self.data.len())
    }
}

#[derive(Clone)]
pub struct OutputBudget {
    gate: Option<Arc<Semaphore>>,
}

impl OutputBudget {
    pub fn gated() -> OutputBudget {
        OutputBudget { gate: Some(Arc::new(Semaphore::new(OUTPUT_QUEUE_MAX))) }
    }

    pub fn ungated() -> OutputBudget {
        OutputBudget { gate: None }
    }

    pub async fn admit(&self, data: Bytes) -> Chunk {
        let Some(gate) = &self.gate else {
            return Chunk { data, permit: None };
        };
        let want = data.len().clamp(1, OUTPUT_QUEUE_MAX) as u32;
        let permit = gate.clone().acquire_many_owned(want).await.ok();
        Chunk { data, permit }
    }

    pub fn queued(&self) -> usize {
        self.gate.as_ref().map_or(0, |g| OUTPUT_QUEUE_MAX - g.available_permits())
    }
}

#[derive(Clone)]
pub struct InputBudget {
    gate: Arc<Semaphore>,
}

impl Default for InputBudget {
    fn default() -> Self {
        InputBudget { gate: Arc::new(Semaphore::new(INPUT_PENDING_MAX)) }
    }
}

impl InputBudget {
    pub fn fits(&self, len: usize) -> bool {
        len <= self.gate.available_permits()
    }

    pub fn take(&self, len: usize) -> Option<OwnedSemaphorePermit> {
        self.gate.clone().try_acquire_many_owned(len.clamp(1, INPUT_PENDING_MAX) as u32).ok()
    }

    pub fn pending(&self) -> usize {
        INPUT_PENDING_MAX - self.gate.available_permits()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn gated_output_stops_at_the_queue_max_until_chunks_drop() {
        let budget = OutputBudget::gated();
        let mut held = Vec::new();
        for _ in 0..4 {
            held.push(budget.admit(Bytes::from(vec![1u8; 1024 * 1024])).await);
        }
        assert_eq!(budget.queued(), OUTPUT_QUEUE_MAX);
        assert!(held.iter().all(Chunk::is_gated));
        let waiting = budget.admit(Bytes::from(vec![2u8; 1024]));
        tokio::pin!(waiting);
        assert!(tokio::time::timeout(Duration::from_millis(30), &mut waiting).await.is_err());
        held.pop();
        let chunk = tokio::time::timeout(Duration::from_secs(1), &mut waiting).await.expect("released");
        assert_eq!(chunk.len(), 1024);
    }

    #[tokio::test]
    async fn ungated_output_never_waits() {
        let budget = OutputBudget::ungated();
        let mut held = Vec::new();
        for _ in 0..8 {
            held.push(budget.admit(Bytes::from(vec![1u8; 1024 * 1024])).await);
        }
        assert_eq!(budget.queued(), 0);
        assert!(held.iter().all(|c| !c.is_gated()));
    }

    #[test]
    fn input_budget_rejects_past_the_pending_max_and_frees_on_drop() {
        let budget = InputBudget::default();
        let a = budget.take(INPUT_PENDING_MAX - 10).expect("fits");
        assert!(!budget.fits(11));
        assert!(budget.take(11).is_none());
        assert_eq!(budget.pending(), INPUT_PENDING_MAX - 10);
        drop(a);
        assert_eq!(budget.pending(), 0);
        assert!(budget.fits(INPUT_PENDING_MAX));
    }
}
