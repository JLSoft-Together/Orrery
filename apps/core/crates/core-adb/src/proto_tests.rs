use super::*;
use crate::msg::*;
use crate::reply::*;

fn all_reqs() -> Vec<Req> {
    vec![
        Req::Hello { proto: PROTO, token: "ab".repeat(16) },
        Req::Ping { nonce: -42 },
        Req::Shutdown,
        Req::Tap { x: 10, y: -20 },
        Req::Touch { action: TouchAction::Move, pointer: 3, x: 1, y: 2, pressure: 0.5 },
        Req::Swipe { x1: 1, y1: 2, x2: 3, y2: 4, ms: 300 },
        Req::Key { keycode: 66, action: KeyAction::Press, meta: 1, repeat: 0 },
        Req::Text { text: "xin chào 😀".into() },
        Req::Scroll { x: 5, y: 6, h: -1.5, v: 2.0 },
        Req::DisplayPower { mode: DisplayPowerMode::Off },
        Req::DisplayPower { mode: DisplayPowerMode::On },
        Req::SetClipboard { text: "clip".into(), paste: true },
        Req::GetClipboard,
        Req::UiTree { flags: UI_VISIBLE_ONLY | UI_INTERACTIVE_ONLY, max_nodes: 400 },
        Req::UiFind(UiQuery { text: "OK".into(), class: "Button".into(), clickable: Some(true), limit: 3, ..Default::default() }),
        Req::UiFind(UiQuery { text_contains: "a".into(), clickable: None, limit: 1, ..Default::default() }),
        Req::UiWaitIdle { idle_ms: 300, timeout_ms: 3000 },
        Req::Frame { max_size: 720, format: FrameFormat::Jpeg, quality: 80 },
        Req::Shell { cmd: "echo hi".into(), timeout_ms: 1000 },
        Req::Getprop { key: "ro.build.version.sdk".into() },
    ]
}

#[test]
fn every_request_roundtrips() {
    for r in all_reqs() {
        let back = Req::decode(r.tag(), &r.body()).unwrap();
        assert_eq!(back, r);
    }
}

#[test]
fn every_reply_roundtrips() {
    let cases = vec![
        (
            tag::HELLO,
            Reply::Hello(HelloInfo {
                agent_ver: "1.0.0".into(),
                sha: "f".repeat(64),
                sdk: 34,
                caps: CAP_INPUT | CAP_SHELL,
                screen_w: 1080,
                screen_h: 2340,
                rotation: 1,
            }),
        ),
        (tag::PING, Reply::Pong(7)),
        (tag::TAP, Reply::Empty),
        (tag::SHUTDOWN, Reply::Empty),
        (tag::DISPLAY_POWER, Reply::Empty),
        (tag::TEXT, Reply::Text(TextVia::Paste)),
        (tag::GET_CLIPBOARD, Reply::Clipboard(Some("x".into()))),
        (tag::GET_CLIPBOARD, Reply::Clipboard(None)),
        (tag::UI_TREE, Reply::UiTree(UiTreeReply { package: "p".into(), cached: true, json: "[]".into() })),
        (tag::UI_FIND, Reply::UiFind("[]".into())),
        (tag::UI_WAIT_IDLE, Reply::Idle(false)),
        (tag::FRAME, Reply::Frame(FrameReply { w: 2, h: 1, format: FrameFormat::Rgba, data: vec![1, 2, 3, 4, 5, 6, 7, 8] })),
        (tag::SHELL, Reply::Shell(ShellReply { exit: 1, out: "err\n".into(), truncated: true })),
        (tag::GETPROP, Reply::Getprop("34".into())),
    ];
    for (t, r) in cases {
        assert_eq!(Reply::decode(t, &r.body()).unwrap(), r);
    }
}

#[test]
fn primitives_are_big_endian() {
    let mut w = BodyWriter::new();
    w.u8(1).u16(0x0203).i32(-2).u32(0x0405_0607).i64(1).f32(1.0).bool(true).str("hi").bytes(&[9]);
    let b = w.finish();
    assert_eq!(&b[..3], &[1, 2, 3]);
    assert_eq!(&b[3..7], &(-2i32).to_be_bytes());
    assert_eq!(&b[7..11], &[4, 5, 6, 7]);
    let mut r = BodyReader::new(&b);
    assert_eq!(r.u8().unwrap(), 1);
    assert_eq!(r.u16().unwrap(), 0x0203);
    assert_eq!(r.i32().unwrap(), -2);
    assert_eq!(r.u32().unwrap(), 0x0405_0607);
    assert_eq!(r.i64().unwrap(), 1);
    assert_eq!(r.f32().unwrap(), 1.0);
    assert!(r.bool().unwrap());
    assert_eq!(r.str().unwrap(), "hi");
    assert_eq!(r.bytes().unwrap(), vec![9]);
    assert!(r.is_done());
    assert!(r.u8().is_err());
}

#[test]
fn frame_header_layout() {
    let mut f = Frame::new(tag::TAP, 0x0102_0304, vec![0xAA, 0xBB]);
    f.flags = FLAG_NO_REPLY;
    let b = f.encode().unwrap();
    assert_eq!(&b[..4], b"JNAG");
    assert_eq!(b[4], VERSION);
    assert_eq!(b[5], tag::TAP);
    assert_eq!(b[6], FLAG_NO_REPLY);
    assert_eq!(b[7], 0);
    assert_eq!(&b[8..12], &[1, 2, 3, 4]);
    assert_eq!(&b[12..16], &[0, 0, 0, 2]);
    assert_eq!(decode_frame(&b).unwrap(), (f, 18));
}

#[test]
fn bad_frames_are_rejected() {
    let good = Frame::new(tag::PING, 1, vec![0; 8]).encode().unwrap();
    let mut bad_magic = good.clone();
    bad_magic[0] = b'X';
    assert!(matches!(decode_frame(&bad_magic), Err(ProtoError::BadMagic(_))));
    let mut bad_ver = good.clone();
    bad_ver[4] = 9;
    assert_eq!(decode_frame(&bad_ver), Err(ProtoError::BadVersion(9)));
    let mut too_big = good.clone();
    too_big[12..16].copy_from_slice(&(MAX_BODY + 1).to_be_bytes());
    assert_eq!(decode_frame(&too_big), Err(ProtoError::TooLarge(MAX_BODY + 1)));
    assert_eq!(decode_frame(&good[..10]), Err(ProtoError::Truncated));
    assert_eq!(decode_frame(&good[..20]), Err(ProtoError::Truncated));
    let huge = Frame::new(1, 1, vec![0; MAX_BODY as usize + 1]);
    assert!(matches!(huge.encode(), Err(ProtoError::TooLarge(_))));
}

#[tokio::test]
async fn read_frame_handles_eof_truncation_and_errors() {
    let good = Frame::new(tag::PING, 5, vec![1, 2, 3]).encode().unwrap();
    let mut r: &[u8] = &good;
    assert_eq!(read_frame(&mut r).await.unwrap().req_id, 5);
    assert_eq!(read_frame(&mut r).await, Err(ProtoError::Eof));
    let mut half: &[u8] = &good[..8];
    assert_eq!(read_frame(&mut half).await, Err(ProtoError::Truncated));
    let mut body_cut: &[u8] = &good[..17];
    assert_eq!(read_frame(&mut body_cut).await, Err(ProtoError::Truncated));
    let mut big = good.clone();
    big[12..16].copy_from_slice(&u32::MAX.to_be_bytes());
    let mut rb: &[u8] = &big;
    assert_eq!(read_frame(&mut rb).await, Err(ProtoError::TooLarge(u32::MAX)));
}

#[test]
fn error_frame_and_codes() {
    let f = Frame::error(9, ErrorCode::Unsupported, "ui");
    assert_eq!(f.tag, TAG_ERROR);
    assert_eq!(decode_error(&f.body).unwrap(), (ErrorCode::Unsupported, "ui".into()));
    for v in 1..=8u16 {
        assert_eq!(ErrorCode::from_u16(v).as_u16(), v);
    }
}

#[test]
fn bad_enum_values_fail() {
    let mut w = BodyWriter::new();
    w.u8(9).i32(0).i32(0).i32(0).f32(0.0);
    assert!(Req::decode(tag::TOUCH, &w.finish()).is_err());
    assert!(Req::decode(0x7E, &[]).is_err());
    assert!(Reply::decode(tag::TEXT, &[5]).is_err());
}

#[test]
fn display_power_wire_format() {
    assert_eq!(tag::DISPLAY_POWER, 0x16);
    assert_eq!(Req::DisplayPower { mode: DisplayPowerMode::Off }.body(), vec![0]);
    assert_eq!(Req::DisplayPower { mode: DisplayPowerMode::On }.body(), vec![2]);
    assert!(Req::decode(tag::DISPLAY_POWER, &[1]).is_err());
    assert!(Req::decode(tag::DISPLAY_POWER, &[]).is_err());
}

#[test]
fn ui_tree_json_parses_into_ui_nodes() {
    let nodes = crate::fake::sample_nodes();
    let t = UiTreeReply { package: "com.example".into(), cached: false, json: serde_json::to_string(&nodes).unwrap() };
    assert_eq!(t.nodes().unwrap(), nodes);
    assert!(serde_json::to_string(&nodes).unwrap().contains("\"bounds\":[0,0,1080,200]"));
}
