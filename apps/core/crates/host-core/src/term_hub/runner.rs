use super::*;

pub(super) struct Pending {
    pub(super) id: String,
    pub(super) pid: u32,
    pub(super) cwd: String,
    pub(super) replay: bool,
}

pub(super) struct Runner {
    pub(super) board: Arc<TermBoard>,
    pub(super) track: Arc<Mutex<Track>>,
    pub(super) sink: TermSink,
    pub(super) view: bool,
    pub(super) own: Option<Weak<PtyClient>>,
    pub(super) id: Option<String>,
    pub(super) pending: Option<Pending>,
    pub(super) tap: Option<Arc<dyn LifeTap>>,
}

impl Runner {
    pub(super) fn emit_ready(&mut self, p: Pending, size: Option<(u16, u16)>) {
        let (cols, rows) = {
            let mut t = lock(&self.track);
            if let Some((c, r)) = size {
                t.resize(c, r);
            }
            t.size()
        };
        self.board.register(&p.id, p.pid, self.own.clone(), Some(Arc::downgrade(&self.track)));
        self.id = Some(p.id.clone());
        (self.sink)(TermEvent::Ready { id: p.id, pid: p.pid, cwd: p.cwd, replay: p.replay, cols, rows });
    }

    pub(super) fn flush_pending(&mut self) {
        if let Some(p) = self.pending.take() {
            self.emit_ready(p, None);
        }
    }

    pub(super) fn on_event(&mut self, ev: ClientEvent) -> bool {
        if let Some(tap) = &self.tap {
            tap.on_client(&ev);
        }
        match ev {
            ClientEvent::Ready { id, pid, cwd, replay, si, .. } => {
                lock(&self.track).ready(si.as_deref(), replay, wall_ms());
                let p = Pending { id, pid, cwd, replay };
                if self.view {
                    self.pending = Some(p);
                } else {
                    self.emit_ready(p, None);
                }
                false
            }
            ClientEvent::Resized { cols, rows } => {
                match self.pending.take() {
                    Some(p) => self.emit_ready(p, Some((cols, rows))),
                    None => {
                        lock(&self.track).resize(cols, rows);
                        (self.sink)(TermEvent::Resized { cols, rows });
                    }
                }
                false
            }
            ClientEvent::Data(chunk) => {
                self.flush_pending();
                let delta = lock(&self.track).feed(chunk.as_slice(), wall_ms());
                (self.sink)(TermEvent::Data(chunk.as_slice().to_vec()));
                drop(chunk);
                if !delta.is_empty() {
                    (self.sink)(TermEvent::Marks(delta));
                }
                false
            }
            ClientEvent::Reattaching { .. } => {
                let delta = lock(&self.track).reset();
                if let Some(id) = &self.id {
                    self.board.set_screen(id, ScreenAsk::Unread, None, wall_ms());
                }
                if !delta.is_empty() {
                    (self.sink)(TermEvent::Marks(delta));
                }
                false
            }
            ClientEvent::Exit { code } => {
                self.flush_pending();
                if let Some(id) = &self.id {
                    self.board.exited(id, code);
                }
                (self.sink)(TermEvent::Exit { code });
                false
            }
            other => {
                self.flush_pending();
                let Some(out) = map_event(other) else { return false };
                let last = matches!(out, TermEvent::Gone | TermEvent::Closed);
                (self.sink)(out);
                last
            }
        }
    }

    pub(super) fn poll_menu(&mut self) {
        let now = wall_ms();
        let seen = lock(&self.track).poll_menu(now);
        if let (Some((screen, seen)), Some(id)) = (seen, &self.id) {
            self.board.set_screen(id, screen, seen, now);
        }
    }

    pub(super) fn deadline(&self) -> Option<Duration> {
        let due = lock(&self.track).menu_deadline()?;
        Some(Duration::from_millis(due.saturating_sub(wall_ms())))
    }

    pub(super) fn finish(&mut self) {
        if let Some(id) = self.id.take() {
            self.board.release(&id);
        }
    }
}
