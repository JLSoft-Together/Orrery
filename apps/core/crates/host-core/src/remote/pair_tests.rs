use core_remote_proto::pair::{LanAddr, PairCode, PairTicket};

use super::devices::Devices;
use super::ctx::MAX_PAIR_TRIES;
use super::link::{CLOSE_DEVICE, CLOSE_HANDSHAKE, CLOSE_RATE};
use super::pair::{clean_name, Pairing, MAX_NAME, MAX_PAIR_FAILS, MAX_QR_FAILS, PAIR_TTL};
use super::test_util::*;

#[test]
fn a_phone_pairs_over_localhost_from_the_qr_alone_and_then_opens_a_session() {
    let rig = rig("pair-ok", "", false);
    rig.remote.enable(true);
    assert_eq!(rig.remote.bound().len(), 1);
    let started = rig.remote.pair_start().unwrap();
    let qr = decode_qr(&started);
    assert_eq!(qr.lan, vec![LanAddr::new("127.0.0.1", rig.addr().port())]);
    assert_eq!(&qr.mkey, &rig.desktop_key());
    assert!(qr.relay.is_none());
    assert!(qr.ticket.is_none());
    assert_eq!(started["relay"], false);
    assert_eq!(started["lan"], 1);
    assert!(qr.exp <= super::config::now_secs() + PAIR_TTL && PAIR_TTL == 600);
    assert_eq!(rig.remote.status()["pairing"]["relay"], false);
    let rt = runtime();
    let phone = Phone::new("phone-1");
    let reply = rt.block_on(pair(rig.addr(), &qr, &phone)).unwrap();
    assert_eq!(reply["t"], "pair.ok");
    assert_eq!(reply["name"], "Test PC");
    assert_eq!(reply["machine"].as_str(), Some(qr.machine.as_str()));
    assert_eq!(Devices::load(&rig.dir).list()[0].platform, "android");
    assert_eq!(Devices::load(&rig.dir).list()[0].paired_via, "qr");
    assert_eq!(Devices::load(&rig.dir).list()[0].name, "Pixel Test");
    let saved = Devices::load(&rig.dir);
    assert_eq!(saved.list().len(), 1);
    assert_eq!(saved.list()[0].device_id, "phone-1");
    assert!(rig.remote.status()["pairing"].is_null());
    let desktop = rig.desktop_key();
    let welcome = rt.block_on(async {
        let (mut ws, mut t) = session(rig.addr(), &desktop, &phone).await.unwrap();
        hello(&mut ws, &mut t).await
    });
    assert_eq!(welcome["ok"], true);
    assert_eq!(welcome["re"], "h1");
    assert_eq!(Devices::load(&rig.dir).list()[0].platform, "android");
    rig.remote.enable(false);
}

#[test]
fn a_failed_save_while_pairing_keeps_the_pending_revoke_of_that_device() {
    let rig = rig("pair-holdkeep", "", false);
    rig.remote.enable(true);
    let ctx = rig.remote.ctx().unwrap();
    ctx.hold.hold("phone-h", std::time::Duration::from_secs(30), std::time::Instant::now());
    std::fs::create_dir_all(rig.dir.join("devices.json.tmp")).unwrap();
    let qr = decode_qr(&rig.remote.pair_start().unwrap());
    let reply = runtime().block_on(pair(rig.addr(), &qr, &Phone::new("phone-h"))).unwrap();
    assert_eq!(reply["t"], "pair.denied");
    assert!(ctx.hold.is_held("phone-h"));
    rig.remote.enable(false);
}

#[test]
fn a_used_code_is_refused_the_second_time() {
    let rig = rig("pair-once", "", false);
    rig.remote.enable(true);
    let qr = decode_qr(&rig.remote.pair_start().unwrap());
    let rt = runtime();
    assert_eq!(rt.block_on(pair(rig.addr(), &qr, &Phone::new("a"))).unwrap()["t"], "pair.ok");
    assert_eq!(rt.block_on(pair(rig.addr(), &qr, &Phone::new("b"))), Err(Some(CLOSE_DEVICE)));
    assert_eq!(Devices::load(&rig.dir).list().len(), 1);
    rig.remote.enable(false);
}

#[test]
fn wrong_codes_up_to_the_max_from_one_ip_bar_that_ip_but_keep_the_qr_shown_for_other_sources() {
    let rig = rig("pair-wrong", "", false);
    rig.remote.enable(true);
    let good = decode_qr(&rig.remote.pair_start().unwrap());
    let mut bad = good.clone();
    bad.code = PairCode::generate().unwrap();
    let rt = runtime();
    assert_eq!(MAX_PAIR_TRIES, MAX_PAIR_FAILS);
    for _ in 0..MAX_PAIR_FAILS {
        assert_eq!(rt.block_on(pair(rig.addr(), &bad, &Phone::new("x"))), Err(Some(CLOSE_HANDSHAKE)));
    }
    assert!(!rig.remote.status()["pairing"].is_null());
    assert!(rig.remote.status()["pairEnded"].is_null());
    assert_eq!(rt.block_on(pair(rig.addr(), &good, &Phone::new("y"))), Err(Some(CLOSE_RATE)));
    assert!(!rig.remote.status()["pairing"].is_null());
    assert!(Devices::load(&rig.dir).list().is_empty());
    let state = rig.remote.guard_call(&serde_json::json!({ "op": "get" }))["state"].clone();
    let log = state["log"].as_array().unwrap();
    assert_eq!(log.iter().filter(|e| e["why"] == "code").map(|e| e["n"].as_u64().unwrap_or(1)).sum::<u64>(), MAX_PAIR_FAILS as u64);
    assert!(log.iter().all(|e| e["ip"] == "127.0.0.1" && e["via"] == "lan" && e["result"] == "fail"));
    let text = state.to_string();
    let b64 = |c: &PairCode| base64::Engine::encode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, c.as_bytes());
    assert!(!text.contains(&b64(&good.code)) && !text.contains(&b64(&bad.code)));
    rig.remote.enable(false);
}

#[test]
fn a_failed_scan_keeps_the_same_qr_usable_and_pairing_needs_no_confirm() {
    let rig = rig("pair-retry", "", false);
    rig.remote.enable(true);
    let good = decode_qr(&rig.remote.pair_start().unwrap());
    let mut bad = good.clone();
    bad.code = PairCode::generate().unwrap();
    let rt = runtime();
    assert_eq!(rt.block_on(pair(rig.addr(), &bad, &Phone::new("d"))), Err(Some(CLOSE_HANDSHAKE)));
    assert!(!rig.remote.status()["pairing"].is_null());
    assert_eq!(rt.block_on(pair(rig.addr(), &good, &Phone::new("d"))).unwrap()["t"], "pair.ok");
    assert_eq!(Devices::load(&rig.dir).list().len(), 1);
    assert_eq!(rig.remote.status()["pairEnded"], "paired");
    assert!(rig.remote.status()["pairing"].is_null());
    rig.remote.enable(false);
}

#[test]
fn without_a_shown_qr_or_after_cancel_pairing_is_refused() {
    let rig = rig("pair-none", "", false);
    rig.remote.enable(true);
    let qr = decode_qr(&rig.remote.pair_start().unwrap());
    rig.remote.pair_cancel();
    assert_eq!(runtime().block_on(pair(rig.addr(), &qr, &Phone::new("c"))), Err(Some(CLOSE_DEVICE)));
    rig.remote.enable(false);
    assert!(rig.remote.pair_start().is_err());
}

#[test]
fn an_expired_code_gives_no_ticket_and_a_code_is_used_once() {
    let p = Pairing::default();
    let (_, exp) = p.start(1_000, None).unwrap();
    assert_eq!(exp, 1_000 + PAIR_TTL);
    assert!(p.ticket(exp - 1).is_some());
    assert!(p.ticket(exp).is_none());
    assert!(p.active(exp).is_none());
    p.start(2_000, None).unwrap();
    let old = p.ticket(2_000).unwrap();
    p.start(2_001, None).unwrap();
    let fresh = p.ticket(2_001).unwrap();
    assert!(!p.consume(&old));
    assert!(p.consume(&fresh));
    assert!(!p.consume(&fresh));
}

#[test]
fn device_names_lose_control_and_bidi_characters_and_are_capped() {
    assert_eq!(clean_name("  Pixel\u{202E}lexiP\u{200B}\n "), "PixellexiP");
    assert_eq!(clean_name("\u{2066}\u{202A}"), "Phone");
    assert_eq!(clean_name(&"x".repeat(100)).chars().count(), MAX_NAME);
}

#[test]
fn per_source_failures_bar_one_source_and_the_total_cancels_the_code_and_disarms_the_relay() {
    let p = Pairing::default();
    let armed = p.armed();
    let ticket = PairTicket::generate().unwrap();
    let (_, exp) = p.start(1_000, Some(&ticket)).unwrap();
    assert_eq!(*armed.borrow(), Some((ticket.hash(), exp)));
    assert_eq!(p.active(1_000), Some((exp, true)));
    let old = p.ticket(1_000).unwrap();
    p.start(1_001, Some(&ticket)).unwrap();
    assert!(!p.fail(&old, "lan:10.0.0.9"));
    let cur = p.ticket(1_001).unwrap();
    for _ in 0..MAX_PAIR_FAILS {
        assert!(!p.fail(&cur, "lan:10.0.0.9"));
    }
    assert!(p.barred(&cur, "lan:10.0.0.9"));
    assert!(!p.barred(&cur, "lan:10.0.0.10"));
    assert!(!p.barred(&cur, "relay:10.0.0.9"));
    assert!(p.active(1_001).is_some());
    assert!(armed.borrow().is_some());
    for i in MAX_PAIR_FAILS..MAX_QR_FAILS - 1 {
        assert!(!p.fail(&cur, &format!("lan:10.0.1.{i}")));
    }
    assert!(p.active(1_001).is_some());
    assert!(p.fail(&cur, "lan:10.0.2.1"));
    assert!(p.active(1_001).is_none());
    assert_eq!(p.ended(), Some("tries"));
    assert_eq!(*armed.borrow(), None);
    assert!(!p.fail(&cur, "lan:10.0.2.1"));
    p.start(1_002, None).unwrap();
    assert_eq!(p.ended(), None);
    assert_eq!(*armed.borrow(), None);
    let t = p.ticket(1_002).unwrap();
    assert!(p.consume(&t));
    assert_eq!(*armed.borrow(), None);
    assert_eq!(p.ended(), None);
    p.succeed();
    assert_eq!(p.ended(), Some("paired"));
    p.start(1_003, None).unwrap();
    p.succeed();
    assert_eq!(p.ended(), None, "a new code on screen is not paired yet");
}

#[test]
fn home_lan_addresses_are_never_struck_and_pairing_reasons_never_strike() {
    use super::guard_hooks::{is_home_lan, PAIR_WHYS};
    let ip = |s: &str| s.parse::<std::net::IpAddr>().unwrap();
    for home in ["192.168.1.20", "10.0.0.9", "172.16.4.2", "169.254.3.3", "100.101.5.6", "fd12::1", "fe80::1", "::ffff:192.168.0.7"] {
        assert!(is_home_lan(ip(home)), "{home}");
    }
    for away in ["127.0.0.1", "203.0.113.7", "8.8.8.8", "100.128.0.1", "2001:db8::5"] {
        assert!(!is_home_lan(ip(away)), "{away}");
    }
    assert!(PAIR_WHYS.contains(&"code") && !PAIR_WHYS.contains(&"handshake"));
    assert_eq!(super::text::shown_name("«»“”\"\u{200B}\t"), "?");
}
