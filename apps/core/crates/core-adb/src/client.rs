use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, ReadHalf, WriteHalf};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::AbortHandle;

use crate::AgentError;
use crate::msg::Req;
use crate::proto::{self, BodyReader, BodyWriter, Frame, REPLY_BIT, TAG_ERROR, decode_error, read_frame, tag};
use crate::reply::{HelloInfo, Reply};

pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);
const QUEUE: usize = 256;

type Waiter = oneshot::Sender<Result<Frame, AgentError>>;

struct Pending {
    waiter: Waiter,
    written: bool,
}

impl Pending {
    fn lost(self) -> (Waiter, AgentError) {
        let e = if self.written { AgentError::Closed } else { AgentError::not_sent("connection closed") };
        (self.waiter, e)
    }
}

#[derive(Default)]
struct State {
    pending: HashMap<u32, Pending>,
    closed: bool,
}

struct Shared {
    state: Mutex<State>,
    tx: mpsc::Sender<(u32, Vec<u8>)>,
    next: AtomicU32,
    info: OnceLock<HelloInfo>,
    closed: watch::Sender<bool>,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn close(&self) {
        let drained: Vec<Pending> = {
            let mut st = self.lock();
            st.closed = true;
            st.pending.drain().map(|(_, p)| p).collect()
        };
        for p in drained {
            let (w, e) = p.lost();
            let _ = w.send(Err(e));
        }
        self.closed.send_replace(true);
    }

    fn take(&self, id: u32) -> Option<Pending> {
        self.lock().pending.remove(&id)
    }

    fn mark_written(&self, id: u32) -> bool {
        match self.lock().pending.get_mut(&id) {
            Some(p) => {
                p.written = true;
                true
            }
            None => false,
        }
    }

    fn next_id(&self) -> u32 {
        loop {
            let id = self.next.fetch_add(1, Ordering::Relaxed);
            if id != 0 {
                return id;
            }
        }
    }
}

struct Tasks(Vec<AbortHandle>);

impl Drop for Tasks {
    fn drop(&mut self) {
        for t in &self.0 {
            t.abort();
        }
    }
}

#[derive(Clone)]
pub struct AgentClient {
    shared: Arc<Shared>,
    _tasks: Arc<Tasks>,
}

impl std::fmt::Debug for AgentClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AgentClient").field("closed", &self.is_closed()).field("info", &self.info()).finish()
    }
}

impl AgentClient {
    pub fn new<S>(stream: S) -> Self
    where
        S: AsyncRead + AsyncWrite + Send + 'static,
    {
        let (rd, wr) = tokio::io::split(stream);
        let (tx, rx) = mpsc::channel(QUEUE);
        let shared = Arc::new(Shared {
            state: Mutex::new(State::default()),
            tx,
            next: AtomicU32::new(1),
            info: OnceLock::new(),
            closed: watch::Sender::new(false),
        });
        let r = tokio::spawn(reader(rd, shared.clone()));
        let w = tokio::spawn(writer(wr, rx, shared.clone()));
        Self { shared, _tasks: Arc::new(Tasks(vec![r.abort_handle(), w.abort_handle()])) }
    }

    pub fn is_closed(&self) -> bool {
        *self.shared.closed.borrow()
    }

    pub async fn closed(&self) {
        let mut rx = self.shared.closed.subscribe();
        let _ = rx.wait_for(|c| *c).await;
    }

    pub fn info(&self) -> Option<&HelloInfo> {
        self.shared.info.get()
    }

    pub(super) fn set_info(&self, info: HelloInfo) {
        let _ = self.shared.info.set(info);
    }

    pub fn pending(&self) -> usize {
        self.shared.lock().pending.len()
    }

    pub async fn round_trip(&self, t: u8, body: Vec<u8>, timeout: Duration) -> Result<Frame, AgentError> {
        let id = self.shared.next_id();
        let bytes = Frame::new(t, id, body).encode()?;
        let (otx, orx) = oneshot::channel();
        {
            let mut st = self.shared.lock();
            if st.closed {
                return Err(AgentError::not_sent("connection closed"));
            }
            st.pending.insert(id, Pending { waiter: otx, written: false });
        }
        let wait = async {
            self.shared.tx.send((id, bytes)).await.map_err(|_| AgentError::not_sent("writer gone"))?;
            orx.await.map_err(|_| AgentError::Closed)?
        };
        match tokio::time::timeout(timeout, wait).await {
            Ok(Err(e)) => match self.shared.take(id) {
                Some(p) if !p.written => Err(AgentError::not_sent(e)),
                _ => Err(e),
            },
            Ok(r) => r,
            Err(_) => match self.shared.take(id) {
                Some(p) if !p.written => Err(AgentError::not_sent("queue timeout")),
                _ => Err(AgentError::Timeout(format!("tag {t:#04x} after {} ms", timeout.as_millis()))),
            },
        }
    }

    pub fn close(&self) {
        self.shared.close();
    }

    pub async fn call(&self, req: &Req, timeout: Duration) -> Result<Reply, AgentError> {
        let t = req.tag();
        let f = self.round_trip(t, req.body(), timeout).await?;
        reply_of(t, &f)
    }

    pub async fn batch(&self, reqs: &[Req], stop_on_error: bool, timeout: Duration) -> Result<Vec<Result<Reply, AgentError>>, AgentError> {
        let body = batch_body(reqs, stop_on_error)?;
        let f = self.round_trip(tag::BATCH, body, timeout).await?;
        if f.tag == TAG_ERROR {
            return Err(remote(&f.body));
        }
        if f.tag != tag::BATCH | REPLY_BIT {
            return Err(AgentError::UnexpectedReply { want: tag::BATCH, got: f.tag });
        }
        parse_batch_reply(reqs, &f.body)
    }
}

pub fn batch_body(reqs: &[Req], stop_on_error: bool) -> Result<Vec<u8>, AgentError> {
    let count = u16::try_from(reqs.len()).map_err(|_| proto::ProtoError::Body(format!("batch too long: {}", reqs.len())))?;
    let mut w = BodyWriter::new();
    w.u16(count);
    let mut subs = Vec::new();
    for (i, r) in reqs.iter().enumerate() {
        Frame::new(r.tag(), i as u32 + 1, r.body()).encode_into(&mut subs)?;
    }
    w.raw(&subs).bool(stop_on_error);
    Ok(w.finish())
}

pub fn parse_batch_reply(reqs: &[Req], body: &[u8]) -> Result<Vec<Result<Reply, AgentError>>, AgentError> {
    let mut r = BodyReader::new(body);
    let count = r.u16()? as usize;
    if count > reqs.len() {
        return Err(proto::ProtoError::Body(format!("batch reply count {count} > {}", reqs.len())).into());
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let (f, used) = proto::decode_frame(r.rest())?;
        r.advance(used)?;
        let idx = (f.req_id as usize).checked_sub(1).filter(|i| *i < reqs.len());
        let Some(idx) = idx else {
            return Err(proto::ProtoError::Body(format!("batch reply req_id {}", f.req_id)).into());
        };
        out.push(reply_of(reqs[idx].tag(), &f));
    }
    Ok(out)
}

fn remote(body: &[u8]) -> AgentError {
    match decode_error(body) {
        Ok((code, msg)) => AgentError::Remote { code, msg },
        Err(e) => AgentError::Proto(e),
    }
}

fn sensitive(t: u8) -> bool {
    matches!(t, tag::TEXT | tag::SET_CLIPBOARD | tag::GET_CLIPBOARD | tag::UI_TREE | tag::UI_FIND | tag::SHELL)
}

fn reply_of(req_tag: u8, f: &Frame) -> Result<Reply, AgentError> {
    if f.tag == TAG_ERROR {
        return Err(match remote(&f.body) {
            AgentError::Remote { code, .. } if sensitive(req_tag) => AgentError::Remote { code, msg: String::new() },
            e => e,
        });
    }
    if f.tag != req_tag | REPLY_BIT {
        return Err(AgentError::UnexpectedReply { want: req_tag, got: f.tag });
    }
    Ok(Reply::decode(req_tag, &f.body)?)
}

async fn reader<S: AsyncRead>(mut rd: ReadHalf<S>, shared: Arc<Shared>) {
    while let Ok(f) = read_frame(&mut rd).await {
        if let Some(p) = shared.take(f.req_id) {
            let _ = p.waiter.send(Ok(f));
        }
    }
    shared.close();
}

async fn writer<S: AsyncWrite>(mut wr: WriteHalf<S>, mut rx: mpsc::Receiver<(u32, Vec<u8>)>, shared: Arc<Shared>) {
    let mut stopped = shared.closed.subscribe();
    loop {
        let next = tokio::select! {
            m = rx.recv() => m,
            _ = stopped.wait_for(|c| *c) => None,
        };
        let Some((id, bytes)) = next else { break };
        if !shared.mark_written(id) {
            continue;
        }
        if wr.write_all(&bytes).await.is_err() || wr.flush().await.is_err() {
            shared.close();
            break;
        }
    }
    let _ = tokio::time::timeout(Duration::from_millis(200), wr.shutdown()).await;
}

#[cfg(test)]
#[path = "client_tests.rs"]
mod tests;
