use std::net::TcpStream;

use core_remote_proto::frame::{Chunker, Kind};
use core_remote_proto::Transport;
use serde_json::{json, Value};
use tungstenite::protocol::frame::coding::CloseCode;
use tungstenite::protocol::CloseFrame;
use tungstenite::{Message, WebSocket};

pub struct Conn {
    pub ws: WebSocket<TcpStream>,
    pub tr: Transport,
}

pub fn close(ws: &mut WebSocket<TcpStream>, code: u16) {
    let _ = ws.close(Some(CloseFrame { code: CloseCode::Library(code), reason: "".into() }));
    let _ = ws.flush();
    let _ = ws.read();
}

pub fn send_frame(ws: &mut WebSocket<TcpStream>, tr: &mut Transport, kind: Kind, stream: u32, payload: &[u8]) {
    for frame in Chunker::new(kind, stream, payload).unwrap() {
        let sealed = tr.seal(&frame.encode().unwrap()).unwrap();
        let _ = ws.send(Message::Binary(sealed.into()));
    }
}

pub fn send_json(ws: &mut WebSocket<TcpStream>, tr: &mut Transport, value: &Value) {
    send_frame(ws, tr, Kind::Json, 0, value.to_string().as_bytes());
}

impl Conn {
    pub fn json(&mut self, value: &Value) {
        send_json(&mut self.ws, &mut self.tr, value);
    }

    pub fn pty(&mut self, stream: u32, payload: &[u8]) {
        send_frame(&mut self.ws, &mut self.tr, Kind::PtyOut, stream, payload);
    }

    pub fn ok(&mut self, id: &Value) {
        self.json(&json!({"re": id, "ok": true}));
    }

    pub fn fail(&mut self, id: &Value, error: &str) {
        self.json(&json!({"re": id, "ok": false, "error": error}));
    }

    pub fn data(&mut self, id: &Value, body: Value) {
        self.json(&json!({"re": id, "ok": true, "data": body}));
    }
}
