use super::*;

pub struct Conn {
    pub gen: u64,
    pub tx: mpsc::Sender<Vec<u8>>,
    pub budget: Arc<Budget>,
    pub pairing: bool,
}

#[derive(Default)]
pub struct Conns {
    pub(super) map: HashMap<u16, Conn>,
    pub(super) next_gen: u64,
}

impl Conns {
    pub fn open(&mut self, conn: u16, pairing: bool) -> Option<(u64, mpsc::Receiver<Vec<u8>>, Arc<Budget>)> {
        if self.map.len() >= MAX_CONNS && !self.map.contains_key(&conn) {
            return None;
        }
        self.map.remove(&conn);
        self.next_gen += 1;
        let (tx, rx) = mpsc::channel(INBOX);
        let budget = Arc::new(Budget::default());
        self.map.insert(conn, Conn { gen: self.next_gen, tx, budget: budget.clone(), pairing });
        Some((self.next_gen, rx, budget))
    }

    pub fn close(&mut self, conn: u16, gen: Option<u64>) {
        if self.map.get(&conn).is_some_and(|c| gen.is_none_or(|g| g == c.gen)) {
            self.map.remove(&conn);
        }
    }

    pub fn current(&self, conn: u16, gen: u64) -> bool {
        self.map.get(&conn).is_some_and(|c| c.gen == gen)
    }

    pub fn has(&self, conn: u16) -> bool {
        self.map.contains_key(&conn)
    }

    pub fn pairing(&self, conn: u16) -> bool {
        self.map.get(&conn).is_some_and(|c| c.pairing)
    }

    pub fn data(&mut self, conn: u16, bytes: &[u8]) {
        let ok = match self.map.get(&conn) {
            Some(c) => c.budget.take(bytes.len()) && c.tx.try_send(bytes.to_vec()).is_ok(),
            None => return,
        };
        if !ok {
            self.map.remove(&conn);
        }
    }
}
