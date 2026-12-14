use crate::dto::{AgentRowDto, ChangesDto, FrameDto, HeaderDto, RowStatus, TerminalRowDto};

const TOOLS: [&str; 6] = ["Read", "Edit", "Bash", "Grep", "Write", "Task"];
const STATUSES: [RowStatus; 4] = [RowStatus::Idle, RowStatus::Running, RowStatus::Waiting, RowStatus::Error];

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next_u64() % n as u64) as usize }
    }
}

pub struct FakeVm {
    terminals: Vec<TerminalRowDto>,
    agents: Vec<AgentRowDto>,
    order: Vec<String>,
    dirty_t: Vec<bool>,
    dirty_a: Vec<bool>,
    dirty_list_t: Vec<usize>,
    dirty_list_a: Vec<usize>,
    order_dirty: bool,
    header_dirty: bool,
    need_full: bool,
    pending_events: u32,
    rev: u64,
    clock_ms: u64,
    rng: Rng,
}

impl FakeVm {
    pub fn new(terminals: u32, agents: u32, seed: u64) -> Self {
        let terms: Vec<TerminalRowDto> = (0..terminals).map(make_terminal).collect();
        let tn = terms.len().max(1);
        let ags: Vec<AgentRowDto> = (0..agents).map(|i| make_agent(i, (i as usize) % tn)).collect();
        let order = terms.iter().map(|t| t.id.clone()).collect();
        FakeVm {
            dirty_t: vec![false; terms.len()],
            dirty_a: vec![false; ags.len()],
            dirty_list_t: Vec::new(),
            dirty_list_a: Vec::new(),
            terminals: terms,
            agents: ags,
            order,
            order_dirty: false,
            header_dirty: false,
            need_full: true,
            pending_events: 0,
            rev: 0,
            clock_ms: 0,
            rng: Rng::new(seed),
        }
    }

    pub fn rev(&self) -> u64 {
        self.rev
    }

    pub fn request_full(&mut self) {
        self.need_full = true;
    }

    pub fn apply_events(&mut self, n: u32, now_ms: u64) {
        self.clock_ms = now_ms;
        for _ in 0..n {
            self.apply_one();
        }
        self.pending_events = self.pending_events.saturating_add(n);
    }

    fn apply_one(&mut self) {
        let roll = self.rng.below(100);
        if roll < 70 && !self.terminals.is_empty() {
            let i = self.rng.below(self.terminals.len());
            let pick = self.rng.below(STATUSES.len());
            let tool = TOOLS[self.rng.below(TOOLS.len())];
            let file = self.rng.below(500);
            let t = &mut self.terminals[i];
            t.status = STATUSES[pick];
            t.waiting = t.status == RowStatus::Waiting;
            t.activity = format!("{tool} src/module_{file}.rs");
            t.updated_ms = self.clock_ms;
            t.unread = t.unread.wrapping_add(1) % 100;
            t.cpu_pct = (file % 100) as f32;
            self.mark_t(i);
            self.header_dirty = true;
        } else if roll < 95 && !self.agents.is_empty() {
            let i = self.rng.below(self.agents.len());
            let pick = self.rng.below(STATUSES.len());
            let tool = TOOLS[self.rng.below(TOOLS.len())];
            let a = &mut self.agents[i];
            a.status = STATUSES[pick];
            a.tool = tool.to_string();
            a.updated_ms = self.clock_ms;
            self.mark_a(i);
        } else if self.order.len() > 1 {
            let a = self.rng.below(self.order.len());
            let b = self.rng.below(self.order.len());
            self.order.swap(a, b);
            self.order_dirty = true;
        }
    }

    fn mark_t(&mut self, i: usize) {
        if !self.dirty_t[i] {
            self.dirty_t[i] = true;
            self.dirty_list_t.push(i);
        }
    }

    fn mark_a(&mut self, i: usize) {
        if !self.dirty_a[i] {
            self.dirty_a[i] = true;
            self.dirty_list_a.push(i);
        }
    }

    pub fn has_changes(&self) -> bool {
        self.need_full || !self.dirty_list_t.is_empty() || !self.dirty_list_a.is_empty() || self.order_dirty
    }

    pub fn take_frame(&mut self, emit_ns: u64) -> Option<FrameDto> {
        if !self.has_changes() {
            return None;
        }
        let base_rev = self.rev;
        self.rev += 1;
        let full = self.need_full;
        let changes = if full {
            ChangesDto {
                upserted: self.terminals.clone(),
                removed: Vec::new(),
                agents_upserted: self.agents.clone(),
                agents_removed: Vec::new(),
            }
        } else {
            ChangesDto {
                upserted: self.dirty_list_t.iter().map(|&i| self.terminals[i].clone()).collect(),
                removed: Vec::new(),
                agents_upserted: self.dirty_list_a.iter().map(|&i| self.agents[i].clone()).collect(),
                agents_removed: Vec::new(),
            }
        };
        let send_order = full || self.order_dirty;
        let frame = FrameDto {
            rev: self.rev,
            base_rev,
            full,
            changes,
            terminal_order: if send_order { Some(self.order.clone()) } else { None },
            order_changed: self.order_dirty,
            header: if full || self.header_dirty { Some(self.header()) } else { None },
            urgent: false,
            emit_ns,
            events: self.pending_events,
        };
        self.clear_dirty();
        Some(frame)
    }

    fn clear_dirty(&mut self) {
        for &i in &self.dirty_list_t {
            self.dirty_t[i] = false;
        }
        for &i in &self.dirty_list_a {
            self.dirty_a[i] = false;
        }
        self.dirty_list_t.clear();
        self.dirty_list_a.clear();
        self.order_dirty = false;
        self.header_dirty = false;
        self.need_full = false;
        self.pending_events = 0;
    }

    pub fn header(&self) -> HeaderDto {
        let mut h = HeaderDto { total: self.terminals.len() as u32, agents: self.agents.len() as u32, ..HeaderDto::default() };
        for t in &self.terminals {
            match t.status {
                RowStatus::Running => h.running += 1,
                RowStatus::Waiting => h.waiting += 1,
                _ => {}
            }
        }
        h
    }

    pub fn frame_of_rows(n: u32, rev: u64, emit_ns: u64) -> FrameDto {
        let upserted: Vec<TerminalRowDto> = (0..n)
            .map(|i| {
                let mut t = make_terminal(i);
                t.activity = format!("Edit src/module_{}.rs", rev.wrapping_add(i as u64) % 500);
                t.updated_ms = rev;
                t.status = STATUSES[(rev as usize + i as usize) % STATUSES.len()];
                t.unread = (rev % 100) as u32;
                t
            })
            .collect();
        FrameDto {
            rev,
            base_rev: rev.saturating_sub(1),
            full: false,
            changes: ChangesDto { upserted, ..ChangesDto::default() },
            terminal_order: None,
            order_changed: false,
            header: None,
            urgent: false,
            emit_ns,
            events: n,
        }
    }
}

fn make_terminal(i: u32) -> TerminalRowDto {
    TerminalRowDto {
        id: format!("term-{i:04}"),
        title: format!("claude {i} : feature branch work"),
        project: format!("project-{}", i % 12),
        status: RowStatus::Idle,
        agent_count: i % 4,
        activity: String::from("Read README.md"),
        updated_ms: 0,
        unread: 0,
        waiting: false,
        cpu_pct: 0.0,
    }
}

fn make_agent(i: u32, terminal: usize) -> AgentRowDto {
    AgentRowDto {
        id: format!("agent-{i:04}"),
        terminal_id: format!("term-{terminal:04}"),
        name: format!("sub-agent {i}"),
        status: RowStatus::Idle,
        tool: String::from("Read"),
        updated_ms: 0,
    }
}
