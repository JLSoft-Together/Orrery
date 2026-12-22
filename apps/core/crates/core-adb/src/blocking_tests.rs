use std::time::Duration;

use tokio::runtime::Runtime;

use super::*;
use crate::fake_adb::FakeAdb;
use crate::proto::tag;

const SERIAL: &str = "emulator-5554";

fn rig(push_delay_ms: u64) -> (Runtime, FakeAdb, AgentPool) {
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
    let adb = FakeAdb::new(SERIAL, Duration::from_millis(push_delay_ms));
    let addr = rt.block_on(adb.listen()).unwrap();
    (rt, adb, AgentPool::new(AdbServer::at(addr.to_string())))
}

#[test]
fn nothing_is_deployed_until_a_command_needs_it() {
    let (_rt, adb, pool) = rig(0);
    let agent = pool.agent(SERIAL);
    agent.ui_release().unwrap();
    assert!(!agent.is_connected());
    assert_eq!((adb.pushes(), adb.starts()), (0, 0));
    agent.tap(1, 2).unwrap();
    assert!(agent.is_connected());
    assert_eq!((adb.pushes(), adb.starts()), (1, 1));
    agent.ui_release().unwrap();
    assert!(adb.agent().unwrap().received().iter().any(|f| f.tag == tag::UI_RELEASE));
}

#[test]
fn parallel_ensure_deploys_once() {
    let (_rt, adb, pool) = rig(150);
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let agent = pool.agent(SERIAL);
            std::thread::spawn(move || agent.ensure())
        })
        .collect();
    for w in workers {
        w.join().unwrap().unwrap();
    }
    assert_eq!((adb.pushes(), adb.starts()), (1, 1));
}

#[test]
fn a_second_pool_reuses_the_running_agent() {
    let (rt, adb, _) = rig(0);
    let addr = rt.block_on(adb.listen()).unwrap();
    AgentPool::new(AdbServer::at(addr.to_string())).agent(SERIAL).ensure().unwrap();
    AgentPool::new(AdbServer::at(addr.to_string())).agent(SERIAL).ensure().unwrap();
    assert_eq!((adb.pushes(), adb.starts()), (1, 1));
}

#[test]
fn every_command_round_trips() {
    let (_rt, adb, pool) = rig(0);
    let a = pool.agent(SERIAL);
    assert_eq!(a.hello().unwrap().screen_w, 1080);
    a.swipe(0, 0, 1, 1, Duration::from_millis(10)).unwrap();
    a.key(4).unwrap();
    assert_eq!(a.text("abc").unwrap(), TextVia::Keys);
    a.set_clipboard("copied", false).unwrap();
    assert_eq!(a.clipboard().unwrap().as_deref(), Some("copied"));
    assert_eq!(a.ui_tree(0, 100).unwrap().nodes().unwrap().len(), 2);
    assert_eq!(a.ui_find(&UiQuery { text: "OK".into(), limit: 1, ..Default::default() }).unwrap().len(), 1);
    assert!(a.ui_wait_idle(Duration::from_millis(10), Duration::from_millis(100)).unwrap());
    assert_eq!(a.frame(720, FrameFormat::Jpeg, 80).unwrap().w, 2);
    a.display_power(DisplayPowerMode::Off).unwrap();
    assert_eq!(adb.agent().unwrap().display_power(), Some(DisplayPowerMode::Off));
    assert_eq!(a.batch(vec![Req::Ping { nonce: 1 }], true).unwrap().len(), 1);
}

#[test]
fn unplugged_device_drops_the_connection_and_reports_not_sent() {
    let (_rt, adb, pool) = rig(0);
    let a = pool.agent(SERIAL);
    a.tap(1, 1).unwrap();
    adb.unplug();
    for _ in 0..200 {
        if !a.is_connected() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!a.is_connected());
    let e = a.tap(1, 1).unwrap_err();
    assert!(e.is_not_sent() && e.may_fallback(), "{e:?}");
    adb.replug();
    a.tap(1, 1).unwrap();
    assert_eq!(adb.starts(), 2);
    pool.retain(&[]);
    assert!(!a.is_connected());
}

#[test]
fn disconnect_after_sending_is_not_reported_as_not_sent() {
    let (_rt, adb, pool) = rig(0);
    let a = pool.agent(SERIAL);
    a.ensure().unwrap();
    let fake = adb.agent().unwrap();
    fake.configure(|c| {
        c.hang.insert(tag::TAP);
    });
    let tapping = {
        let a = a.clone();
        std::thread::spawn(move || a.tap(1, 1))
    };
    for _ in 0..200 {
        if fake.received().iter().any(|f| f.tag == tag::TAP) {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    fake.kill();
    let e = tapping.join().unwrap().unwrap_err();
    assert_eq!(e, AgentError::Closed);
    assert!(!e.may_fallback());
}

#[test]
fn blocking_calls_do_not_panic_inside_another_runtime() {
    let (rt, _adb, pool) = rig(0);
    let inside = rt.block_on(async {
        let a = pool.agent(SERIAL);
        tokio::task::spawn_blocking(move || a.tap(1, 1)).await.unwrap()
    });
    inside.unwrap();
    let current = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    current.block_on(async { pool.agent(SERIAL).tap(2, 2) }).unwrap();
}

#[test]
fn the_token_never_travels_in_a_command() {
    let (_rt, adb, pool) = rig(0);
    pool.agent(SERIAL).ensure().unwrap();
    let token = adb.token().unwrap();
    let all = adb.commands();
    assert!(all.iter().any(|c| c.contains("app_process / ")), "{all:?}");
    assert!(!all.iter().any(|c| c.contains(&token) || c.contains("--token")), "{all:?}");
}

#[test]
fn a_busy_agent_that_answers_late_is_not_replaced() {
    let (rt, adb, first) = rig(0);
    first.agent(SERIAL).ensure().unwrap();
    adb.slow_connects(1);
    let addr = rt.block_on(adb.listen()).unwrap();
    let again = AgentPool::new(AdbServer::at(addr.to_string())).agent(SERIAL);
    again.ensure().unwrap();
    assert_eq!((adb.pushes(), adb.starts()), (1, 1));
}

#[test]
fn a_release_that_gets_no_answer_is_an_error() {
    let (_rt, adb, pool) = rig(0);
    let a = pool.agent(SERIAL);
    a.ensure().unwrap();
    adb.agent().unwrap().configure(|c| {
        c.unsupported.insert(tag::UI_RELEASE);
    });
    assert!(a.ui_release().is_err());
    adb.agent().unwrap().kill();
    let other = AgentPool::new(AdbServer::new(1)).agent(SERIAL);
    other.ui_release().unwrap();
}

#[test]
fn missing_server_is_not_sent() {
    let a = AgentPool::new(AdbServer::new(1)).agent(SERIAL);
    let e = a.text("typed-secret").unwrap_err();
    assert!(e.is_not_sent(), "{e:?}");
    assert!(!e.to_string().contains("typed-secret"));
    a.ui_release().unwrap();
}

#[test]
fn two_orrery_copies_do_not_keep_replacing_each_other() {
    let other = "1".repeat(64);
    let (rt, adb, ours) = rig(0);
    let a = ours.agent(SERIAL);
    a.ensure().unwrap();
    assert_eq!(adb.starts(), 1);
    adb.other_copy_deploys(&other);
    for _ in 0..200 {
        if !a.is_connected() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(a.hello().unwrap().sha, other);
    assert_eq!(adb.starts(), 1);

    let addr = rt.block_on(adb.listen()).unwrap();
    let fresh = AgentPool::new(AdbServer::at(addr.to_string())).agent(SERIAL);
    assert_eq!(fresh.hello().unwrap().sha, crate::DEX_SHA);
    assert_eq!(adb.starts(), 2);
}
