pub const BOOKMARKS_MAX: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BookmarkKind {
    Manual,
    Error,
    Server,
}

impl BookmarkKind {
    pub fn as_str(self) -> &'static str {
        match self {
            BookmarkKind::Manual => "manual",
            BookmarkKind::Error => "error",
            BookmarkKind::Server => "server",
        }
    }

    pub fn label_key(self) -> &'static str {
        match self {
            BookmarkKind::Manual => "termMarks.manual",
            BookmarkKind::Error => "termMarks.error",
            BookmarkKind::Server => "termMarks.server",
        }
    }

    pub fn label_param(self) -> Option<&'static str> {
        match self {
            BookmarkKind::Manual => None,
            BookmarkKind::Error => Some("code"),
            BookmarkKind::Server => Some("host"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bookmark {
    pub id: u64,
    pub kind: BookmarkKind,
    pub line: i64,
    pub detail: String,
    pub hash: u64,
}

#[derive(Debug)]
pub struct BookmarkList {
    items: Vec<Bookmark>,
    seq: u64,
    max: usize,
    dropped: Vec<u64>,
}

impl Default for BookmarkList {
    fn default() -> Self {
        Self::new(BOOKMARKS_MAX)
    }
}

impl BookmarkList {
    pub fn new(max: usize) -> Self {
        BookmarkList { items: Vec::new(), seq: 0, max, dropped: Vec::new() }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn get(&self, id: u64) -> Option<&Bookmark> {
        self.items.iter().find(|b| b.id == id)
    }

    pub fn take_dropped(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.dropped)
    }

    pub fn add(&mut self, kind: BookmarkKind, line: i64, detail: &str) -> Option<u64> {
        if self.at(line).is_some() {
            return None;
        }
        self.seq += 1;
        let id = self.seq;
        self.items.push(Bookmark { id, kind, line, detail: detail.to_owned(), hash: 0 });
        while self.items.len() > self.max {
            let top = self.sorted()[0].id;
            self.drop_mark(top);
        }
        Some(id)
    }

    pub fn set_hash(&mut self, id: u64, hash: u64) {
        if let Some(b) = self.items.iter_mut().find(|b| b.id == id) {
            b.hash = hash;
        }
    }

    pub fn at(&self, line: i64) -> Option<&Bookmark> {
        self.items.iter().find(|b| b.line == line)
    }

    pub fn drop_mark(&mut self, id: u64) -> bool {
        let Some(i) = self.items.iter().position(|b| b.id == id) else {
            return false;
        };
        self.items.remove(i);
        self.dropped.push(id);
        true
    }

    pub fn clear(&mut self) {
        for b in std::mem::take(&mut self.items) {
            self.dropped.push(b.id);
        }
    }

    pub fn prune(&mut self, oldest: i64) -> usize {
        let lost: Vec<u64> = self.items.iter().filter(|b| b.line < oldest).map(|b| b.id).collect();
        for id in &lost {
            self.drop_mark(*id);
        }
        lost.len()
    }

    pub fn sorted(&self) -> Vec<&Bookmark> {
        let mut out: Vec<&Bookmark> = self.items.iter().collect();
        out.sort_by_key(|b| b.line);
        out
    }

    pub fn near(&self, line: i64, dir: i8, skip: Option<u64>) -> Option<&Bookmark> {
        let mut best: Option<&Bookmark> = None;
        for b in self.sorted() {
            if Some(b.id) == skip {
                continue;
            }
            let at = b.line;
            let better = best.is_none_or(|x| (dir < 0 && at > x.line) || (dir > 0 && at < x.line));
            if ((dir < 0 && at < line) || (dir > 0 && at > line)) && better {
                best = Some(b);
            }
        }
        best
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toggle {
    Added(u64),
    Removed(u64),
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookmarkJump {
    To { id: u64, line: i64 },
    NoPrev,
    NoNext,
}

#[derive(Debug, Default)]
pub struct TermBookmarks {
    list: BookmarkList,
    jumped: Option<(u64, i64)>,
}

pub fn current_line(view_top: i64, at_bottom: bool, cursor_line: i64) -> i64 {
    if at_bottom {
        cursor_line
    } else {
        view_top
    }
}

impl TermBookmarks {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn list(&self) -> &BookmarkList {
        &self.list
    }

    pub fn list_mut(&mut self) -> &mut BookmarkList {
        &mut self.list
    }

    pub fn toggle(&mut self, line: i64) -> Toggle {
        if let Some(id) = self.list.at(line).map(|b| b.id) {
            self.list.drop_mark(id);
            return Toggle::Removed(id);
        }
        self.list.add(BookmarkKind::Manual, line, "").map_or(Toggle::None, Toggle::Added)
    }

    pub fn add_error(&mut self, line: i64, code: i64) -> Option<u64> {
        self.list.add(BookmarkKind::Error, line, &code.to_string())
    }

    pub fn add_server(&mut self, cursor_line: i64, host: &str) -> Option<u64> {
        self.list.add(BookmarkKind::Server, cursor_line, host)
    }

    pub fn jump(&self, view_top: i64, dir: i8, alt: bool) -> Option<BookmarkJump> {
        if alt {
            return None;
        }
        let skip = self.jumped.filter(|&(_, top)| top == view_top).map(|(id, _)| id);
        Some(match self.list.near(view_top, dir, skip) {
            Some(b) => BookmarkJump::To { id: b.id, line: b.line },
            None if dir < 0 => BookmarkJump::NoPrev,
            None => BookmarkJump::NoNext,
        })
    }

    pub fn note_jump(&mut self, id: u64, view_top: i64) {
        self.jumped = Some((id, view_top));
    }

    pub fn clear(&mut self) {
        self.jumped = None;
        self.list.clear();
    }

    pub fn prune(&mut self, oldest: i64) -> usize {
        self.list.prune(oldest)
    }
}
