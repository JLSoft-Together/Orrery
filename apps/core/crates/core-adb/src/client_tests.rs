use std::time::Duration;

use super::*;
use crate::proto::ProtoError;
use crate::fake::FakeAgent;
use crate::msg::{DisplayPowerMode, FrameFormat, KeyAction, TextVia, TouchAction, UiQuery};
use crate::proto::{ErrorCode, HEADER_LEN, MAGIC, MAX_BODY, VERSION, tag};
use crate::reply::ShellReply;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

fn shell(cmd: &str) -> Req {
    Req::Shell { cmd: cmd.into(), timeout_ms: 1000 }
}

async fn authed(fake: &FakeAgent) -> AgentClient {
    let c = fake.connect();
    c.hello(TOKEN).await.unwrap();
    c
}

#[tokio::test]
async fn hello_and_ping() {
    let fake = FakeAgent::new(TOKEN);
    let c = fake.connect();
    let h = c.hello(TOKEN).await.unwrap();
    assert_eq!(h.sdk, 34);
    assert_eq!(c.info().map(|i| i.screen_w), Some(1080));
    assert_eq!(c.ping(99).await.unwrap(), 99);
}

#[tokio::test]
async fn bad_token_is_rejected_and_connection_closed() {
    let fake = FakeAgent::new(TOKEN);
    let c = fake.connect();
    let e = c.hello(&"f".repeat(32)).await.unwrap_err();
    assert!(e.is_unauthorized(), "{e:?}");
    tokio::time::timeout(Duration::from_secs(2), c.closed()).await.unwrap();
    assert_eq!(c.ping(1).await.unwrap_err(), AgentError::not_sent("connection closed"));
}

#[tokio::test]
async fn request_before_hello_is_unauthorized() {
    let fake = FakeAgent::new(TOKEN);
    let c = fake.connect();
    assert!(c.ping(1).await.unwrap_err().is_unauthorized());
}

#[tokio::test]
async fn typed_calls_work() {
    let fake = FakeAgent::new(TOKEN);
    let c = authed(&fake).await;
    c.tap(1, 2).await.unwrap();
    c.touch(TouchAction::Down, 0, 1, 2, 1.0).await.unwrap();
    c.swipe(0, 0, 10, 10, Duration::from_millis(50)).await.unwrap();
    c.key(4, KeyAction::Press, 0, 0).await.unwrap();
    c.scroll(1, 1, 0.0, -1.0).await.unwrap();
    assert_eq!(c.text("abc").await.unwrap(), TextVia::Keys);
    assert_eq!(c.text("chào").await.unwrap(), TextVia::Paste);
    assert_eq!(c.get_clipboard().await.unwrap(), None);
    c.set_clipboard("xin chào", false).await.unwrap();
    assert_eq!(c.get_clipboard().await.unwrap().as_deref(), Some("xin chào"));
    let tree = c.ui_tree(0, 400, Duration::from_secs(2)).await.unwrap();
    assert_eq!(tree.nodes().unwrap().len(), 2);
    let q = UiQuery { text: "OK".into(), clickable: Some(true), limit: 1, ..Default::default() };
    let hits = c.ui_find(&q, Duration::from_secs(2)).await.unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].center(), (300, 360));
    assert!(c.ui_wait_idle(Duration::from_millis(100), Duration::from_secs(1)).await.unwrap());
    let f = c.frame(720, FrameFormat::Rgba, 80, Duration::from_secs(2)).await.unwrap();
    assert_eq!(f.data.len(), 16);
    let s = c.call(&Req::Shell { cmd: "echo hi".into(), timeout_ms: 1000 }, Duration::from_secs(1)).await.unwrap();
    assert_eq!(s, Reply::Shell(ShellReply { exit: 0, out: "echo hi\n".into(), truncated: false }));
    let p = c.call(&Req::Getprop { key: "ro.build.version.sdk".into() }, Duration::from_secs(1)).await.unwrap();
    assert_eq!(p, Reply::Getprop("34".into()));
}

#[tokio::test]
async fn display_power_sets_mode_and_maps_unsupported() {
    let fake = FakeAgent::new(TOKEN);
    let c = authed(&fake).await;
    assert_eq!(fake.display_power(), None);
    c.display_power(DisplayPowerMode::Off).await.unwrap();
    assert_eq!(fake.display_power(), Some(DisplayPowerMode::Off));
    c.display_power(DisplayPowerMode::On).await.unwrap();
    assert_eq!(fake.display_power(), Some(DisplayPowerMode::On));
    fake.configure(|cfg| {
        cfg.unsupported.insert(tag::DISPLAY_POWER);
    });
    let e = c.display_power(DisplayPowerMode::Off).await.unwrap_err();
    assert!(e.is_unsupported(), "{e:?}");
    assert_eq!(fake.display_power(), Some(DisplayPowerMode::On));
}

#[tokio::test]
async fn unsupported_and_unknown_tag_map_to_errors() {
    let fake = FakeAgent::new(TOKEN);
    fake.configure(|c| {
        c.unsupported.insert(tag::FRAME);
    });
    let c = authed(&fake).await;
    let e = c.frame(720, FrameFormat::Jpeg, 80, Duration::from_secs(1)).await.unwrap_err();
    assert_eq!(e.code(), Some(ErrorCode::Unsupported));
    assert!(e.is_unsupported());
    let f = c.round_trip(0x7E, Vec::new(), Duration::from_secs(1)).await.unwrap();
    assert_eq!(f.tag, crate::proto::TAG_ERROR);
    assert_eq!(crate::proto::decode_error(&f.body).unwrap().0, ErrorCode::UnknownTag);
}

#[tokio::test]
async fn concurrent_requests_resolve_out_of_order() {
    let fake = FakeAgent::new(TOKEN);
    fake.configure(|c| {
        c.delays.insert(tag::UI_TREE, Duration::from_millis(150));
        c.delays.insert(tag::SHELL, Duration::from_millis(60));
    });
    let c = authed(&fake).await;
    let started = tokio::time::Instant::now();
    let order = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let (o1, o2, o3) = (order.clone(), order.clone(), order.clone());
    let (c1, c2, c3) = (c.clone(), c.clone(), c.clone());
    let a = tokio::spawn(async move {
        c1.ui_tree(0, 10, Duration::from_secs(2)).await.unwrap();
        o1.lock().unwrap().push("tree");
    });
    let b = tokio::spawn(async move {
        c2.call(&shell("x"), Duration::from_secs(2)).await.unwrap();
        o2.lock().unwrap().push("shell");
    });
    let d = tokio::spawn(async move {
        let mut got = Vec::new();
        for i in 0..20 {
            got.push(c3.ping(i).await.unwrap());
        }
        assert_eq!(got, (0..20).collect::<Vec<_>>());
        o3.lock().unwrap().push("ping");
    });
    let _ = tokio::join!(a, b, d);
    assert_eq!(*order.lock().unwrap(), vec!["ping", "shell", "tree"]);
    assert!(started.elapsed() < Duration::from_millis(1000));
    assert_eq!(c.pending(), 0);
}

#[tokio::test]
async fn timeout_removes_pending_and_client_stays_usable() {
    let fake = FakeAgent::new(TOKEN);
    fake.configure(|c| {
        c.hang.insert(tag::UI_TREE);
    });
    let c = authed(&fake).await;
    let e = c.ui_tree(0, 10, Duration::from_millis(80)).await.unwrap_err();
    assert!(matches!(e, AgentError::Timeout(_)), "{e:?}");
    assert_eq!(c.pending(), 0);
    assert_eq!(c.ping(5).await.unwrap(), 5);
}

#[tokio::test]
async fn closing_mid_request_fails_all_pending_with_closed() {
    let fake = FakeAgent::new(TOKEN);
    fake.configure(|c| {
        c.hang.insert(tag::SHELL);
        c.hang.insert(tag::UI_TREE);
    });
    let c = authed(&fake).await;
    let (c1, c2) = (c.clone(), c.clone());
    let a = tokio::spawn(async move { c1.call(&shell("x"), Duration::from_secs(5)).await });
    let b = tokio::spawn(async move { c2.ui_tree(0, 1, Duration::from_secs(5)).await });
    for _ in 0..100 {
        if c.pending() == 2 && fake.received().len() >= 3 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(c.pending(), 2);
    fake.kill();
    let ra = tokio::time::timeout(Duration::from_secs(2), a).await.unwrap().unwrap();
    let rb = tokio::time::timeout(Duration::from_secs(2), b).await.unwrap().unwrap();
    assert_eq!(ra.unwrap_err(), AgentError::Closed);
    assert_eq!(rb.unwrap_err(), AgentError::Closed);
    assert!(c.is_closed());
    assert!(c.tap(1, 1).await.unwrap_err().is_not_sent());
}

#[tokio::test]
async fn batch_runs_in_order_and_stops_on_error() {
    let fake = FakeAgent::new(TOKEN);
    fake.configure(|c| {
        c.unsupported.insert(tag::FRAME);
    });
    let c = authed(&fake).await;
    let reqs = vec![
        Req::Tap { x: 1, y: 1 },
        Req::UiWaitIdle { idle_ms: 10, timeout_ms: 100 },
        Req::Frame { max_size: 100, format: FrameFormat::Png, quality: 50 },
        Req::Ping { nonce: 3 },
    ];
    let all = c.batch(&reqs, false, Duration::from_secs(2)).await.unwrap();
    assert_eq!(all.len(), 4);
    assert_eq!(all[0], Ok(Reply::Empty));
    assert_eq!(all[1], Ok(Reply::Idle(true)));
    assert!(all[2].as_ref().unwrap_err().is_unsupported());
    assert_eq!(all[3], Ok(Reply::Pong(3)));
    let stopped = c.batch(&reqs, true, Duration::from_secs(2)).await.unwrap();
    assert_eq!(stopped.len(), 3);
}

#[tokio::test]
async fn batch_reply_with_bad_req_id_is_rejected() {
    let reqs = vec![Req::Ping { nonce: 1 }];
    let mut w = crate::proto::BodyWriter::new();
    let mut sub = Vec::new();
    crate::proto::Frame::new(tag::PING | 0x80, 7, Reply::Pong(1).body()).encode_into(&mut sub).unwrap();
    w.u16(1).raw(&sub);
    assert!(parse_batch_reply(&reqs, &w.finish()).is_err());
}

#[tokio::test]
async fn tcp_fake_and_shutdown() {
    let fake = FakeAgent::new(TOKEN);
    let addr = fake.listen().await.unwrap();
    let s = tokio::net::TcpStream::connect(addr).await.unwrap();
    let c = AgentClient::new(s);
    c.hello(TOKEN).await.unwrap();
    c.shutdown().await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), c.closed()).await.unwrap();
    fake.kill();
}

#[tokio::test]
async fn dropping_client_stops_tasks() {
    let fake = FakeAgent::new(TOKEN);
    let c = authed(&fake).await;
    let weak = std::sync::Arc::downgrade(&c.shared);
    drop(c);
    for _ in 0..50 {
        if weak.upgrade().is_none() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("client tasks still alive");
}

#[tokio::test]
async fn timeout_after_write_is_not_not_sent() {
    let fake = FakeAgent::new(TOKEN);
    fake.configure(|c| {
        c.delays.insert(tag::TAP, Duration::from_millis(300));
    });
    let c = authed(&fake).await;
    let e = c.call(&Req::Tap { x: 1, y: 2 }, Duration::from_millis(50)).await.unwrap_err();
    assert!(matches!(e, AgentError::Timeout(_)), "{e:?}");
    assert!(!e.is_not_sent());
    assert_eq!(c.pending(), 0);
    assert!(fake.received().iter().any(|f| f.tag == tag::TAP));
}

#[tokio::test]
async fn close_marks_unsent_and_written_requests() {
    let fake = FakeAgent::new(TOKEN);
    fake.configure(|c| {
        c.hang.insert(tag::KEY);
    });
    let c = authed(&fake).await;
    let c1 = c.clone();
    let a = tokio::spawn(async move { c1.key(4, KeyAction::Press, 0, 0).await });
    for _ in 0..100 {
        if fake.received().iter().any(|f| f.tag == tag::KEY) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    c.close();
    let ra = tokio::time::timeout(Duration::from_secs(2), a).await.unwrap().unwrap();
    assert_eq!(ra.unwrap_err(), AgentError::Closed);
    let e = c.tap(1, 1).await.unwrap_err();
    assert!(e.is_not_sent(), "{e:?}");
}

#[tokio::test]
async fn ui_release_round_trip() {
    let fake = FakeAgent::new(TOKEN);
    let c = authed(&fake).await;
    c.ui_release(Duration::from_secs(1)).await.unwrap();
    assert!(fake.received().iter().any(|f| f.tag == tag::UI_RELEASE && f.body.is_empty()));
}

#[tokio::test]
async fn late_reply_is_dropped_and_not_delivered_to_the_next_request() {
    let fake = FakeAgent::new(TOKEN);
    fake.configure(|c| {
        c.delays.insert(tag::PING, Duration::from_millis(120));
    });
    let c = authed(&fake).await;
    let e = c.call(&Req::Ping { nonce: 1 }, Duration::from_millis(30)).await.unwrap_err();
    assert!(matches!(e, AgentError::Timeout(_)), "{e:?}");
    fake.configure(|c| c.delays.clear());
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(c.ping(2).await.unwrap(), 2);
    assert_eq!(c.pending(), 0);
    assert!(!c.is_closed());
}

#[tokio::test]
async fn oversized_reply_header_closes_the_connection() {
    let (near, mut far) = tokio::io::duplex(4096);
    let c = AgentClient::new(near);
    let c1 = c.clone();
    let a = tokio::spawn(async move { c1.ping(1).await });
    let mut req = [0u8; HEADER_LEN + 8];
    far.read_exact(&mut req).await.unwrap();
    let mut head = Vec::from(MAGIC);
    head.extend_from_slice(&[VERSION, tag::PING | 0x80, 0, 0]);
    head.extend_from_slice(&req[8..12]);
    head.extend_from_slice(&(MAX_BODY + 1).to_be_bytes());
    far.write_all(&head).await.unwrap();
    let e = tokio::time::timeout(Duration::from_secs(2), a).await.unwrap().unwrap().unwrap_err();
    assert_eq!(e, AgentError::Closed);
    assert!(c.is_closed());
    drop(far);
}

#[tokio::test]
async fn oversized_text_is_refused_before_sending() {
    let fake = FakeAgent::new(TOKEN);
    let c = authed(&fake).await;
    let e = c.text(&"a".repeat(MAX_BODY as usize + 1)).await.unwrap_err();
    assert!(matches!(e, AgentError::Proto(ProtoError::TooLarge(_))), "{e:?}");
    assert_eq!(fake.received().len(), 1);
}

#[tokio::test]
async fn typed_text_and_clipboard_stay_out_of_debug_and_errors() {
    const SECRET: &str = "s3cret-typed-value";
    let fake = FakeAgent::new(TOKEN);
    let c = authed(&fake).await;
    c.set_clipboard(SECRET, false).await.unwrap();
    c.text(SECRET).await.unwrap();
    let got = c.call(&Req::GetClipboard, Duration::from_secs(1)).await.unwrap();
    let mut shown = format!("{got:?} {:?} {:?} {:?}", Req::Text { text: SECRET.into() }, fake.received(), c);
    shown += &format!("{:?}", crate::msg::UiQuery { text: SECRET.into(), ..Default::default() });
    shown += &format!("{:?}", crate::reply::parse_nodes(&format!("\"{SECRET}\"")).unwrap_err());
    assert!(!shown.contains(SECRET), "{shown}");
}

#[tokio::test]
async fn agent_error_message_is_blanked_for_text_requests() {
    let (near, mut far) = tokio::io::duplex(4096);
    let c = AgentClient::new(near);
    let c1 = c.clone();
    let a = tokio::spawn(async move { c1.text("hello").await });
    let f = crate::proto::read_frame(&mut far).await.unwrap();
    let err = crate::proto::Frame::error(f.req_id, ErrorCode::Failed, "cannot type hello");
    far.write_all(&err.encode().unwrap()).await.unwrap();
    let e = a.await.unwrap().unwrap_err();
    assert_eq!(e, AgentError::Remote { code: ErrorCode::Failed, msg: String::new() });
}
