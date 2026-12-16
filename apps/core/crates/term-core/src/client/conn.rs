use super::*;

pub(super) async fn connect_ws(endpoint: &Endpoint) -> Result<Ws, ()> {
    let attempt = async {
        let mut req = endpoint.url.as_str().into_client_request().map_err(|_| ())?;
        let headers = req.headers_mut();
        headers.insert("origin", HeaderValue::from_static(NATIVE_ORIGIN));
        headers.insert("sec-websocket-protocol", HeaderValue::from_str(&endpoint.protocol).map_err(|_| ())?);
        let authority = req.uri().authority().ok_or(())?.as_str().to_owned();
        let stream = TcpStream::connect(authority).await.map_err(|_| ())?;
        let _ = stream.set_nodelay(true);
        client_async_with_config(req, stream, None).await.map(|(ws, _)| ws).map_err(|_| ())
    };
    tokio::time::timeout(CONNECT_TIMEOUT, attempt).await.map_err(|_| ())?
}

pub(super) fn first_message(launch: &Launch, shared: &Shared) -> String {
    let (cols, rows) = shared.size();
    match launch {
        Launch::Spawn(spec) => spec.to_value(cols, rows).to_string(),
        Launch::Attach { id, mode: AttachMode::Own } => json!({ "t": "attach", "id": id, "cols": cols, "rows": rows }).to_string(),
        Launch::Attach { id, mode: AttachMode::View } => json!({ "t": "attach", "id": id, "mode": "view" }).to_string(),
    }
}

pub(super) async fn run(
    endpoint: Endpoint,
    launch: Launch,
    shared: Arc<Shared>,
    mut cmds: UnboundedReceiver<Cmd>,
    events: UnboundedSender<ClientEvent>,
    budget: OutputBudget,
) {
    let mut policy = ReattachPolicy::default();
    let mut session_id: Option<String> = None;
    let mut launch = launch;
    loop {
        let first = first_message(&launch, &shared);
        let outcome = session(&endpoint, first, &shared, &mut cmds, &events, &budget, &mut session_id).await;
        match outcome {
            Outcome::Closed(Some(OVERFLOW_CLOSE)) if session_id.is_some() && !events.is_closed() && policy.allow(Instant::now()) => {
                let id = session_id.clone().unwrap_or_default();
                let _ = events.send(ClientEvent::Reattaching { attempt: policy.attempts() });
                let _ = events.send(ClientEvent::Data(Chunk::plain(RESET_TERMINAL)));
                launch = Launch::Attach { id, mode: shared.mode };
            }
            Outcome::Closed(code) => {
                let _ = events.send(ClientEvent::Disconnected { code });
                return;
            }
            Outcome::Failed => {
                let _ = events.send(ClientEvent::Disconnected { code: None });
                return;
            }
            Outcome::Gone | Outcome::Detached => return,
        }
    }
}

pub(super) async fn session(
    endpoint: &Endpoint,
    first: String,
    shared: &Shared,
    cmds: &mut UnboundedReceiver<Cmd>,
    events: &UnboundedSender<ClientEvent>,
    budget: &OutputBudget,
    session_id: &mut Option<String>,
) -> Outcome {
    let Ok(ws) = connect_ws(endpoint).await else {
        return Outcome::Failed;
    };
    let (mut sink, mut stream) = ws.split();
    if sink.send(Message::text(first)).await.is_err() {
        return Outcome::Failed;
    }
    let reading = async {
        while let Some(frame) = stream.next().await {
            match frame {
                Ok(Message::Binary(b)) if !b.is_empty() => {
                    let chunk = budget.admit(b).await;
                    if events.send(ClientEvent::Data(chunk)).is_err() {
                        return Outcome::Detached;
                    }
                }
                Ok(Message::Text(t)) => {
                    let Some(ev) = decode(&t, shared, session_id) else {
                        continue;
                    };
                    let gone = matches!(ev, ClientEvent::Gone);
                    if events.send(ev).is_err() {
                        return Outcome::Detached;
                    }
                    if gone {
                        return Outcome::Gone;
                    }
                }
                Ok(Message::Close(f)) => return Outcome::Closed(f.map(|f| u16::from(f.code))),
                Err(_) => return Outcome::Closed(None),
                Ok(_) => {}
            }
        }
        Outcome::Closed(None)
    };
    let writing = async {
        while let Some(cmd) = cmds.recv().await {
            let sent = match cmd {
                Cmd::Text(t) => sink.send(Message::text(t)).await,
                Cmd::Input(bytes, permit) => {
                    let r = sink.send(Message::Binary(bytes)).await;
                    drop(permit);
                    r
                }
                Cmd::Detach => {
                    let _ = sink.close().await;
                    return Outcome::Detached;
                }
            };
            if sent.is_err() {
                std::future::pending::<()>().await;
            }
        }
        Outcome::Detached
    };
    tokio::select! {
        out = reading => out,
        out = writing => out,
    }
}

pub(super) fn decode(raw: &str, shared: &Shared, session_id: &mut Option<String>) -> Option<ClientEvent> {
    let v: Value = serde_json::from_str(raw).ok()?;
    let text = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
    let num = |k: &str| v.get(k).and_then(Value::as_i64);
    let nullable = |k: &str| match v.get(k) {
        Some(Value::Null) => Some(None),
        Some(Value::String(s)) => Some(Some(s.clone())),
        _ => None,
    };
    let t = v.get("t")?.as_str()?;
    Some(match t {
        "ready" => {
            let id = text("id")?;
            *session_id = Some(id.clone());
            if shared.mode == AttachMode::Own {
                shared.resized_by_other.store(false, Ordering::Relaxed);
            }
            ClientEvent::Ready {
                id,
                preset: text("preset").unwrap_or_default(),
                pid: num("pid").unwrap_or(0) as u32,
                cwd: text("cwd").unwrap_or_default(),
                replay: v.get("replay").and_then(Value::as_bool).unwrap_or(false),
                si: text("si"),
                account_missing: v.get("accountMissing").and_then(Value::as_bool).unwrap_or(false),
            }
        }
        "pid" => ClientEvent::Pid(num("pid")? as u32),
        "exit" => ClientEvent::Exit { code: num("code")? },
        "gone" => ClientEvent::Gone,
        "resized" => {
            shared.resized_by_other.store(true, Ordering::Relaxed);
            ClientEvent::Resized { cols: num("cols")? as u16, rows: num("rows")? as u16 }
        }
        "error" => ClientEvent::Error { message: text("message").unwrap_or_default() },
        "cwd" => ClientEvent::Cwd(nullable("cwd")?),
        "branch" => ClientEvent::Branch(nullable("branch")?),
        "owners" => ClientEvent::Owners(v.get("owners")?.clone()),
        "cmd" => match v.get("phase")?.as_str()? {
            "start" => ClientEvent::Cmd(CmdEvent::Start { command: text("command")? }),
            "end" => ClientEvent::Cmd(CmdEvent::End {
                command: text("command")?,
                code: num("code")?,
                ms: v.get("ms")?.as_u64()?,
                cwd: text("cwd"),
            }),
            _ => return None,
        },
        t if t.starts_with("wt.") => ClientEvent::Worktree(v),
        _ => return None,
    })
}
