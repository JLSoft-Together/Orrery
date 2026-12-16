use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use core_remote_proto::frame::{Frame, Kind, Reassembler};
use core_remote_proto::pair::{LanAddr, PairCode, PairResponder, QrPayload};
use core_remote_proto::session;
use core_remote_proto::{Error, StaticKeypair};
use serde_json::{json, Value};
use tungstenite::{Message, WebSocket};

use crate::commands::{self, Session};
use crate::conn::{close, send_frame, send_json, Conn};
use crate::data;
use crate::world::{now_ms, World};
use crate::{extra, viewer};

pub struct Gateway {
    pub desktop: StaticKeypair,
    pub machine_id: String,
    pub name: String,
    pub code: PairCode,
    pub exp: u64,
    pub devices: Mutex<Vec<(String, [u8; 32])>>,
    pub code_used: Mutex<bool>,
    pub port: Mutex<u16>,
    pub world: Mutex<World>,
    pub state: Option<PathBuf>,
}

fn secs() -> u64 {
    now_ms() / 1000
}

impl Gateway {
    pub fn new(exp_in: i64, world: World, state: Option<PathBuf>) -> Arc<Self> {
        let (desktop, devices) = state.as_deref().and_then(crate::state::load).unwrap_or_else(|| (StaticKeypair::generate().unwrap(), Vec::new()));
        let gateway = Arc::new(Self {
            desktop,
            machine_id: "machine-fake-0001".into(),
            name: "Fake Desktop".into(),
            code: PairCode::generate().unwrap(),
            exp: (secs() as i64 + exp_in) as u64,
            devices: Mutex::new(devices),
            code_used: Mutex::new(false),
            port: Mutex::new(0),
            world: Mutex::new(world),
            state,
        });
        gateway.persist();
        gateway
    }

    fn persist(&self) {
        if let Some(path) = &self.state {
            crate::state::save(path, &self.desktop, &self.devices.lock().unwrap());
        }
    }

    pub fn qr(&self) -> String {
        let port = *self.port.lock().unwrap();
        QrPayload {
            machine: self.machine_id.clone(),
            name: self.name.clone(),
            lan: vec![LanAddr::new("127.0.0.1", port)],
            relay: Some("https://relay.example.dev".into()),
            ticket: None,
            mkey: *self.desktop.public(),
            code: self.code.clone(),
            exp: self.exp,
        }
        .encode()
        .unwrap()
    }

    pub fn serve(self: &Arc<Self>, listener: TcpListener) {
        *self.port.lock().unwrap() = listener.local_addr().unwrap().port();
        let gateway = Arc::clone(self);
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let shared = Arc::clone(&gateway);
                thread::spawn(move || shared.handle(stream));
            }
        });
    }

    fn authorized(&self, id: &str, key: &[u8; 32]) -> bool {
        self.devices.lock().unwrap().iter().any(|(known_id, known_key)| known_id == id && known_key == key)
    }

    fn handle(&self, stream: TcpStream) {
        let Ok(mut ws) = tungstenite::accept(stream) else { return };
        let msg1 = loop {
            match ws.read() {
                Ok(Message::Binary(bytes)) => break bytes.to_vec(),
                Ok(Message::Text(_)) | Ok(Message::Ping(_)) | Ok(Message::Pong(_)) => continue,
                _ => return,
            }
        };
        match session::accept(&self.desktop, &msg1, |id, key| self.authorized(id, key)) {
            Ok((accepted, msg2)) => {
                if ws.send(Message::Binary(msg2.into())).is_err() {
                    return;
                }
                self.run_session(Conn { ws, tr: accepted.transport });
            }
            Err(Error::Unauthorized) => close(&mut ws, 4401),
            Err(_) => self.try_pair(ws, &msg1),
        }
    }

    fn try_pair(&self, mut ws: WebSocket<TcpStream>, msg1: &[u8]) {
        if secs() >= self.exp || *self.code_used.lock().unwrap() {
            return close(&mut ws, 4400);
        }
        let Ok((responder, msg2)) = PairResponder::start(&self.desktop, &self.code, &self.machine_id, msg1) else {
            return close(&mut ws, 4400);
        };
        if ws.send(Message::Binary(msg2.into())).is_err() {
            return;
        }
        let msg3 = loop {
            match ws.read() {
                Ok(Message::Binary(bytes)) => break bytes.to_vec(),
                Ok(_) => continue,
                Err(_) => return,
            }
        };
        let Ok(mut device) = responder.finish(&msg3) else { return close(&mut ws, 4400) };
        *self.code_used.lock().unwrap() = true;
        self.devices.lock().unwrap().push((device.device_id.clone(), device.device_static));
        self.persist();
        let reply = json!({"t": "pair.ok", "machine": self.machine_id, "name": self.name, "relay": "https://relay.example.dev"});
        send_json(&mut ws, &mut device.transport, &reply);
        let _ = ws.flush();
        loop {
            if ws.read().is_err() {
                return;
            }
        }
    }

    fn run_session(&self, mut conn: Conn) {
        let _ = conn.ws.get_mut().set_read_timeout(Some(Duration::from_millis(60)));
        let (tx, rx) = channel();
        let sink = self.world.lock().unwrap().add_sink(tx);
        let mut reassembler = Reassembler::new();
        let mut session = Session::new();
        'outer: loop {
            self.world.lock().unwrap().tick();
            while let Ok(event) = rx.try_recv() {
                if event["t"] == "drop" {
                    break 'outer;
                }
                conn.json(&event);
            }
            let cipher = match conn.ws.read() {
                Ok(Message::Binary(bytes)) => bytes.to_vec(),
                Ok(Message::Close(_)) => break,
                Err(tungstenite::Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => continue,
                Err(_) => break,
                Ok(_) => continue,
            };
            let Ok(plain) = conn.tr.open(&cipher) else {
                close(&mut conn.ws, 4400);
                break;
            };
            let Ok(frame) = Frame::decode(&plain) else {
                close(&mut conn.ws, 4400);
                break;
            };
            let Ok(Some(message)) = reassembler.push(frame) else { continue };
            match message.kind {
                Kind::Ping => send_frame(&mut conn.ws, &mut conn.tr, Kind::Ping, 0, &[]),
                Kind::PtyIn => self.pty_input(&mut conn, message.stream, &message.payload),
                Kind::PtyOut => {}
                Kind::Json => {
                    if let Ok(command) = serde_json::from_slice::<Value>(&message.payload) {
                        self.command(&mut conn, &command, &mut session);
                    }
                }
            }
        }
        self.world.lock().unwrap().drop_sink(sink);
    }

    fn pty_input(&self, conn: &mut Conn, stream: u32, payload: &[u8]) {
        let role = self.world.lock().unwrap().role;
        if role != crate::role::Role::Full {
            self.world.lock().unwrap().note(format!("pty.input denied role={}", role.as_str()));
            return;
        }
        self.world.lock().unwrap().note(format!("pty.input {:?}", String::from_utf8_lossy(payload)));
        let mut echoed = b"echo:".to_vec();
        echoed.extend_from_slice(payload);
        conn.pty(stream, &echoed);
    }

    fn command(&self, conn: &mut Conn, command: &Value, session: &mut Session) {
        let id = command["id"].clone();
        let kind = command["t"].as_str().unwrap_or("");
        let brief: String = command.to_string().chars().take(140).collect();
        let (role, allowed) = {
            let mut world = self.world.lock().unwrap();
            let allowed = world.role.allows(kind, command["text"].as_str());
            let role = world.role;
            world.note(format!("cmd {kind} role={} {} {brief}", role.as_str(), if allowed { "ok" } else { "DENIED" }));
            (role, allowed)
        };
        let _ = role;
        if !allowed {
            conn.json(&json!({"re": id, "ok": false, "error": "denied", "detail": "role"}));
            return;
        }
        match kind {
            "hello" => {
                self.hello(conn, &id);
                self.snapshot_events(conn);
                conn.json(&json!({"t": "push.config", "apiKey": "fake-api-key", "appId": "1:123456789:android:fake", "senderId": "123456789", "projectId": "fake-project"}));
            }
            "resync" => {
                conn.ok(&id);
                self.snapshot_events(conn);
            }
            _ => {
                if !(commands::run(conn, self, session, command) || viewer::run(conn, self, session, command) || extra::run(conn, self, session, command)) {
                    conn.fail(&id, "notFound");
                }
            }
        }
    }

    fn hello(&self, conn: &mut Conn, id: &Value) {
        let world = self.world.lock().unwrap();
        conn.json(&json!({
            "re": id, "ok": true, "machine": self.machine_id, "name": self.name, "version": "fake-1", "minProto": 1,
            "chat": 1, "role": world.role.as_str(), "control": true, "os": "windows", "caps": world.caps,
            "dangerRules": world.rules, "theme": {"mode": "dark", "palette": {}}, "locale": "en",
        }));
    }

    fn snapshot_events(&self, conn: &mut Conn) {
        let world = self.world.lock().unwrap();
        conn.json(&data::snapshot(&world));
        conn.json(&data::workspace(&world));
    }
}
