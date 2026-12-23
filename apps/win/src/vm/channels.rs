use gpui::{App, AppContext, Context, Entity, EventEmitter, Global};
use parking_lot::Mutex;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum ChannelError {
    Offline,
    NotPorted(String),
    Failed(String),
}

impl ChannelError {
    pub fn from_text(text: String) -> ChannelError {
        match text.strip_prefix("not ported: ") {
            Some(c) => ChannelError::NotPorted(c.to_owned()),
            None => ChannelError::Failed(text),
        }
    }

    pub fn key(&self) -> &'static str {
        match self {
            ChannelError::Offline => "chan.offline",
            ChannelError::NotPorted(_) => "chan.notPorted",
            ChannelError::Failed(_) => "chan.failed",
        }
    }

    pub fn detail(&self) -> String {
        match self {
            ChannelError::Offline => String::new(),
            ChannelError::NotPorted(c) => c.clone(),
            ChannelError::Failed(e) => e.lines().take(3).collect::<Vec<_>>().join(" "),
        }
    }
}

pub type Reply = Result<Value, ChannelError>;

pub trait Channels: Send + Sync {
    fn call(&self, channel: &str, args: &[Value]) -> Reply;
}

pub struct OfflineChannels;

impl Channels for OfflineChannels {
    fn call(&self, _: &str, _: &[Value]) -> Reply {
        Err(ChannelError::Offline)
    }
}

#[derive(Default)]
pub struct FakeChannels {
    replies: Mutex<HashMap<String, Reply>>,
    calls: Mutex<Vec<(String, Vec<Value>)>>,
}

impl FakeChannels {
    pub fn with(self, channel: &str, reply: Value) -> FakeChannels {
        self.replies.lock().insert(channel.to_owned(), Ok(reply));
        self
    }

    pub fn failing(self, channel: &str, err: ChannelError) -> FakeChannels {
        self.replies.lock().insert(channel.to_owned(), Err(err));
        self
    }

    pub fn set(&self, channel: &str, reply: Value) {
        self.replies.lock().insert(channel.to_owned(), Ok(reply));
    }

    pub fn calls(&self) -> Vec<(String, Vec<Value>)> {
        self.calls.lock().clone()
    }

    pub fn called(&self, channel: &str) -> usize {
        self.calls.lock().iter().filter(|(c, _)| c == channel).count()
    }
}

impl Channels for FakeChannels {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        self.calls.lock().push((channel.to_owned(), args.to_vec()));
        self.replies.lock().get(channel).cloned().unwrap_or_else(|| Err(ChannelError::NotPorted(channel.to_owned())))
    }
}

#[derive(Clone)]
pub struct ChannelHub(pub Arc<dyn Channels>);

impl Global for ChannelHub {}

pub fn hub(cx: &App) -> Arc<dyn Channels> {
    cx.try_global::<ChannelHub>().map(|h| h.0.clone()).unwrap_or_else(|| Arc::new(OfflineChannels))
}

pub fn request<V: 'static>(cx: &mut Context<V>, channel: &str, args: Vec<Value>, done: impl FnOnce(&mut V, Reply, &mut Context<V>) + 'static) {
    let hub = hub(cx);
    request_on(cx, hub, channel, args, done);
}

pub fn request_on<V: 'static>(cx: &mut Context<V>, hub: Arc<dyn Channels>, channel: &str, args: Vec<Value>, done: impl FnOnce(&mut V, Reply, &mut Context<V>) + 'static) {
    let ch = channel.to_owned();
    let task = cx.background_spawn(async move { hub.call(&ch, &args) });
    cx.spawn(async move |this, cx| {
        let reply = task.await;
        let _ = this.update(cx, |v, cx| done(v, reply, cx));
    })
    .detach();
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Load<T> {
    #[default]
    Idle,
    Loading,
    Ready(T),
    Failed(ChannelError),
}

impl<T> Load<T> {
    pub fn ready(&self) -> Option<&T> {
        match self {
            Load::Ready(t) => Some(t),
            _ => None,
        }
    }

    pub fn is_loading(&self) -> bool {
        matches!(self, Load::Loading)
    }

    pub fn from_reply(reply: Reply, parse: impl FnOnce(&Value) -> T) -> Load<T> {
        match reply {
            Ok(v) => Load::Ready(parse(&v)),
            Err(e) => Load::Failed(e),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChannelEvent {
    pub name: String,
    pub payload: Value,
}

#[derive(Default)]
pub struct EventBus {
    pub seen: u64,
}

impl EventEmitter<ChannelEvent> for EventBus {}

#[derive(Clone)]
pub struct Bus(pub Entity<EventBus>);

impl Global for Bus {}

pub const FORWARDED: [&str; 27] = [
    "ccm:gh-event",
    "ccm:editor-save-all",
    "ccm:editor-draft-flush",
    "ccm:accounts-login",
    "ccm:accounts-changed",
    "ccm:run-event",
    "ccm:devfs-progress",
    "ccm:diskclean-progress",
    "ccm:diskmap-dupes-done",
    "ccm:diskmove-progress",
    "ccm:diskmap-snap-new",
    "ccm:diskmap-schedule",
    "ccm:dev-event",
    "ccm:diskmap-progress",
    "ccm:diskmap-done",
    "ccm:diskmap-dupes-progress",
    "ccm:build-event",
    "ccm:telegram-event",
    "ccm:phone-event",
    "ccm:update-event",
    "ccm:awake-event",
    "ccm:prompts-changed",
    "ccm:remote-changed",
    "ccm:preview-changed",
    "ccm:agentdata-event",
    "ccm:organize-changed",
    "ccm:session-adopt-event",
];

pub fn forwarded(event: &str) -> bool {
    FORWARDED.contains(&event)
}

pub fn install_bus(cx: &mut App) -> Entity<EventBus> {
    if let Some(b) = cx.try_global::<Bus>() {
        return b.0.clone();
    }
    let bus = cx.new(|_| EventBus::default());
    cx.set_global(Bus(bus.clone()));
    bus
}

pub fn bus(cx: &App) -> Option<Entity<EventBus>> {
    cx.try_global::<Bus>().map(|b| b.0.clone())
}

pub fn publish(name: &str, payload: Value, cx: &mut App) {
    let bus = install_bus(cx);
    let ev = ChannelEvent { name: name.to_owned(), payload };
    bus.update(cx, |b, cx| {
        b.seen += 1;
        cx.emit(ev);
    });
}

pub fn str_of<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

pub fn bool_of(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub fn num_of(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64)
}

pub fn list_of<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn errors_map_from_core_text() {
        assert_eq!(ChannelError::from_text("not ported: ccm:x".into()), ChannelError::NotPorted("ccm:x".into()));
        assert_eq!(ChannelError::from_text("boom\nmore\nlines\nhidden".into()).detail(), "boom more lines");
        assert_eq!(ChannelError::Offline.key(), "chan.offline");
    }

    #[test]
    fn fake_channels_record_and_reply() {
        let f = FakeChannels::default().with("ccm:a", json!({ "ok": true })).failing("ccm:b", ChannelError::Offline);
        assert_eq!(f.call("ccm:a", &[json!(1)]), Ok(json!({ "ok": true })));
        assert_eq!(f.call("ccm:b", &[]), Err(ChannelError::Offline));
        assert!(matches!(f.call("ccm:c", &[]), Err(ChannelError::NotPorted(_))));
        assert_eq!(f.called("ccm:a"), 1);
        assert_eq!(f.calls()[0].1, vec![json!(1)]);
    }

    #[test]
    fn load_and_helpers() {
        let l: Load<usize> = Load::from_reply(Ok(json!([1, 2])), |v| v.as_array().map_or(0, Vec::len));
        assert_eq!(l.ready(), Some(&2));
        let v = json!({ "a": "x", "b": true, "n": 2.5, "l": [1] });
        assert_eq!((str_of(&v, "a"), bool_of(&v, "b"), num_of(&v, "n"), list_of(&v, "l").len()), (Some("x"), true, Some(2.5), 1));
        assert!(forwarded("ccm:run-event") && !forwarded("ccm:select"));
    }
}
