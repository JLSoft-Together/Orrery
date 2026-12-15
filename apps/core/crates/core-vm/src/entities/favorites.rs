use core_store::event::FavoriteRejectReason;
use core_store::extra::Favorite;

pub fn dir_key(dir: &str) -> String {
    dir.trim_end_matches(['\\', '/']).replace('/', "\\").to_lowercase()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejected {
    pub dir: String,
    pub reason: FavoriteRejectReason,
    pub n: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Favorites {
    pub list: Vec<Favorite>,
    pub rejected: Option<Rejected>,
}

impl Favorites {
    pub fn replace_all(&mut self, next: &[Favorite]) {
        self.list = next.to_vec();
    }

    pub fn move_item(&mut self, from: usize, to: usize) {
        if from >= self.list.len() {
            return;
        }
        let item = self.list.remove(from);
        let at = to.min(self.list.len());
        self.list.insert(at, item);
    }

    pub fn has(&self, dir: Option<&str>) -> bool {
        let Some(dir) = dir.filter(|d| !d.is_empty()) else { return false };
        let key = dir_key(dir);
        self.list.iter().any(|f| dir_key(&f.dir) == key)
    }

    pub fn reject(&mut self, dir: &str, reason: FavoriteRejectReason) {
        let n = self.rejected.as_ref().map_or(0, |r| r.n) + 1;
        self.rejected = Some(Rejected { dir: dir.to_string(), reason, n });
    }
}
