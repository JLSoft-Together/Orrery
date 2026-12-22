use super::dto::Event;
use super::host_view::HostFeed;
use super::touched::Touched;
use async_channel::Sender;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Conn {
    Fixture,
    Cached,
    Connecting,
    Live,
    Offline { retry_secs: u64 },
}

#[derive(Clone, Debug, PartialEq)]
pub enum SourceMsg {
    Conn(Conn),
    Events(Vec<Event>),
    Host(Box<HostFeed>),
    Touched(Touched),
    Screen { terminal_id: String, ansi: String },
}

pub trait SessionSource: Send + 'static {
    fn start(self: Box<Self>, tx: Sender<SourceMsg>);
}
