use std::sync::Arc;
use std::time::Duration;

use core_pty::control::{CoreToMain, MainToCore, Resolved};
use core_pty::hub::{Control, Event, Hub};
use core_pty::ws::{self, Auth};
use term_core::client::{AttachMode, Endpoint, Launch, PtyClient, SpawnSpec, NATIVE_ORIGIN};
use term_core::record::{capture, validate, Recording, Stop};
use term_core::{ModelConfig, Platform, TermModel};
use tokio::net::TcpListener;
use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};

const TOKEN: &str = "t0ken";

struct Replies(UnboundedSender<Event>);

fn command(preset: &str) -> (String, Vec<String>) {
    #[cfg(unix)]
    {
        let body = match preset {
            "interactive" => "stty -echo; printf 'ready\\n'; read line; printf 'got:%s\\n' \"$line\"".to_owned(),
            _ => "printf 'rec-\\033[31mok\\033[0m\\r\\n'".to_owned(),
        };
        ("/bin/sh".to_owned(), vec!["-c".to_owned(), body])
    }
    #[cfg(windows)]
    {
        let _ = preset;
        ("cmd.exe".to_owned(), vec!["/d".to_owned(), "/c".to_owned(), "echo rec-ok".to_owned()])
    }
}

impl Control for Replies {
    fn send(&self, msg: CoreToMain) {
        let CoreToMain::Resolve { rid, msg } = msg else {
            return;
        };
        let preset = msg["preset"].as_str().unwrap_or("shell");
        let id = msg["name"].as_str().unwrap_or("R0").to_owned();
        let (file, args) = command(preset);
        let cwd = std::env::temp_dir().to_string_lossy().into_owned();
        let env: Vec<(String, String)> = std::env::vars().collect();
        let resolved = Resolved { rid, id, file, args, env, cwd, agent_session: None, si: None, account_missing: false };
        let _ = self.0.send(Event::Control(Some(MainToCore::Resolved(resolved))));
    }
}

async fn serve() -> Endpoint {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.expect("bind");
    let port = listener.local_addr().expect("addr").port();
    let (ev_tx, mut ev_rx) = unbounded_channel::<Event>();
    let auth = Arc::new(Auth::new(TOKEN.into(), vec![NATIVE_ORIGIN.into()]));
    let mut hub = Hub::new(Replies(ev_tx.clone()), ev_tx.clone());
    tokio::spawn(async move {
        let mut conn = 1u64;
        loop {
            tokio::select! {
                accepted = listener.accept() => {
                    let Ok((stream, _)) = accepted else { return };
                    tokio::spawn(ws::serve(stream, conn, auth.clone(), ev_tx.clone()));
                    conn += 1;
                }
                ev = ev_rx.recv() => match ev {
                    Some(ev) => hub.handle(ev),
                    None => return,
                },
            }
        }
    });
    Endpoint { url: format!("ws://127.0.0.1:{port}/pty"), protocol: format!("ccm.pty.{TOKEN}") }
}

fn spawn(endpoint: &Endpoint, preset: &str, name: &str) -> (PtyClient, tokio::sync::mpsc::UnboundedReceiver<term_core::ClientEvent>) {
    let spec = SpawnSpec { preset: preset.into(), name: Some(name.into()), ..SpawnSpec::default() };
    PtyClient::connect(&tokio::runtime::Handle::current(), endpoint.clone(), Launch::Spawn(Box::new(spec)), 80, 24)
}

fn replay(rec: &Recording) -> TermModel {
    let mut m = TermModel::new(ModelConfig { cols: rec.cols, rows: rec.rows, scrollback: rec.scrollback, platform: Platform::Windows });
    m.feed(&rec.bytes);
    m
}

#[tokio::test]
async fn records_a_real_shell_to_the_fixture_format() {
    let endpoint = serve().await;
    let (client, mut rx) = spawn(&endpoint, "shell", "R1");
    let mut rec = Recording::new(80, 24, "pty-spawn");
    tokio::time::timeout(Duration::from_secs(20), capture(&mut rx, &mut rec, Stop::Exit)).await.expect("exit within 20s");
    client.detach();

    assert_eq!(rec.exit_code, Some(0));
    assert_eq!(rec.preset.as_deref(), Some("shell"));
    assert!(rec.bytes.windows(6).any(|w| w == b"rec-\x1b[" || w == b"rec-ok"), "bytes: {:?}", String::from_utf8_lossy(&rec.bytes));

    let dir = std::env::temp_dir().join(format!("term-record-{}", std::process::id()));
    rec.write(&dir, "real-shell").unwrap();
    let bin = std::fs::read(dir.join("real-shell.bin")).unwrap();
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("real-shell.json")).unwrap()).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();

    assert_eq!(bin, rec.bytes);
    validate(&meta, bin.len()).unwrap();
    assert_eq!(meta["format"], 1);
    assert_eq!(meta["source"], "pty-spawn");
    assert_eq!(meta["exit_code"], 0);
    assert!(meta["steps"][0]["at_ms"].is_u64());
    assert!(replay(&rec).screen_text().contains("rec-ok"));
}

#[tokio::test]
#[cfg(unix)]
async fn view_attach_records_the_ring_and_typed_input_lands_in_order() {
    let endpoint = serve().await;
    let (owner, mut owner_rx) = spawn(&endpoint, "interactive", "R2");
    let mut ready = Recording::new(80, 24, "pty-spawn");
    capture(&mut owner_rx, &mut ready, Stop::Idle(Duration::from_millis(600))).await;
    assert!(String::from_utf8_lossy(&ready.bytes).contains("ready"));

    let (viewer, mut view_rx) = PtyClient::connect(
        &tokio::runtime::Handle::current(),
        endpoint.clone(),
        Launch::Attach { id: "R2".into(), mode: AttachMode::View },
        80,
        24,
    );
    assert!(owner.input(b"hello\r"));
    let mut rec = Recording::new(80, 24, "pty-view");
    tokio::time::timeout(Duration::from_secs(20), capture(&mut view_rx, &mut rec, Stop::Exit)).await.expect("exit within 20s");
    viewer.detach();
    owner.detach();

    let text = String::from_utf8_lossy(&rec.bytes).into_owned();
    assert!(text.contains("ready") && text.contains("got:hello"), "{text:?}");
    assert!(text.find("ready") < text.find("got:hello"));
    validate(&rec.meta(), rec.bytes.len()).unwrap();
}

#[tokio::test]
#[cfg(unix)]
async fn term_record_binary_writes_a_loadable_fixture() {
    let endpoint = serve().await;
    let dir = std::env::temp_dir().join(format!("term-record-bin-{}", std::process::id()));
    let (url, out) = (endpoint.url.clone(), dir.clone());
    let status = tokio::task::spawn_blocking(move || {
        std::process::Command::new(env!("CARGO_BIN_EXE_term-record"))
            .args(["--url", &url, "--token", TOKEN, "--case", "bin-run", "--spawn", "interactive", "--name", "R3"])
            .args(["--send", "typed\\r", "--until", "exit", "--cols", "100", "--rows", "30", "--out"])
            .arg(&out)
            .output()
    })
    .await
    .unwrap()
    .unwrap();
    assert!(status.status.success(), "{}", String::from_utf8_lossy(&status.stderr));
    let bin = std::fs::read(dir.join("bin-run.bin")).unwrap();
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("bin-run.json")).unwrap()).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    validate(&meta, bin.len()).unwrap();
    assert_eq!((meta["cols"].as_u64(), meta["rows"].as_u64()), (Some(100), Some(30)));
    assert!(String::from_utf8_lossy(&bin).contains("got:typed"));
}
