use super::*;

impl LogState {
    pub(super) fn apply_page(&mut self, list: Vec<LogCommit>, append: bool) {
        if self.mode() == GraphMode::Graph {
            let links: Vec<CommitLink> = list.iter().map(|c| CommitLink { hash: c.hash.clone(), parents: c.parents.clone() }).collect();
            let base = if append { self.graph.clone() } else { GraphState::default() };
            let next = extend_graph(&base, &links);
            self.graph = next.state;
            if append {
                self.rows.extend(next.rows);
            } else {
                self.rows = next.rows;
            }
        } else {
            self.graph = GraphState::default();
            if append {
                self.rows.extend(flat_rows(list.len()));
            } else {
                self.rows = flat_rows(list.len());
            }
        }
        for c in &list {
            self.known_authors.insert(c.author.clone());
        }
        if append {
            self.commits.extend(list);
        } else {
            self.commits = list;
        }
    }

    pub(super) fn listed(&self, hash: &str) -> bool {
        self.commits.iter().any(|c| c.hash == hash)
    }

    pub fn on_page(&mut self, run: u64, append: bool, res: Result<LogPage, String>, now_ms: i64, zone: &dyn Zone) -> Vec<LogCmd> {
        if append {
            return self.on_more(run, res, now_ms, zone);
        }
        if self.disposed {
            return Vec::new();
        }
        if run != self.seq {
            return self.step_reveal(now_ms, zone);
        }
        self.loading = false;
        let mut cmds = Vec::new();
        match res {
            Err(e) => {
                self.page_error = Some(e);
                self.git_rows = 0;
                self.apply_page(Vec::new(), false);
                self.more = false;
            }
            Ok(page) => {
                self.page_error = None;
                self.git_rows = page.commits.len().saturating_sub(page.injected.unwrap_or(0));
                let first = page.commits.first().map(|c| c.hash.clone());
                let keep = self.selected.as_ref().is_some_and(|s| page.commits.iter().any(|c| c.hash == *s));
                self.more = page.more;
                self.apply_page(page.commits, false);
                if !keep {
                    cmds.extend(self.select(first));
                }
            }
        }
        cmds.extend(self.step_reveal(now_ms, zone));
        cmds
    }

    pub fn load_more(&mut self, now_ms: i64, zone: &dyn Zone) -> Vec<LogCmd> {
        let Some(root) = self.root.clone() else {
            return Vec::new();
        };
        if !self.more || self.loading_more || self.loading {
            return Vec::new();
        }
        self.loading_more = true;
        vec![LogCmd::Page { run: self.seq, root, query: to_query(&self.filters, now_ms, self.git_rows as i64, zone), append: true }]
    }

    pub(super) fn on_more(&mut self, run: u64, res: Result<LogPage, String>, now_ms: i64, zone: &dyn Zone) -> Vec<LogCmd> {
        self.loading_more = false;
        if self.disposed {
            return Vec::new();
        }
        if run != self.seq {
            return self.step_reveal(now_ms, zone);
        }
        match res {
            Err(_) => {
                self.more = false;
                self.step_reveal(now_ms, zone)
            }
            Ok(page) => {
                self.git_rows += page.commits.len();
                let seen: BTreeSet<String> = self.commits.iter().map(|c| c.hash.clone()).collect();
                let fresh: Vec<LogCommit> = page.commits.into_iter().filter(|c| !seen.contains(&c.hash)).collect();
                self.apply_page(fresh, true);
                self.more = page.more;
                self.step_reveal(now_ms, zone)
            }
        }
    }

    pub fn select(&mut self, hash: Option<String>) -> Vec<LogCmd> {
        self.selected = hash.clone();
        self.detail_seq += 1;
        let (Some(hash), Some(root)) = (hash, self.root.clone()) else {
            self.detail = None;
            self.detail_loading = false;
            return Vec::new();
        };
        if let Some(i) = self.cache.iter().position(|(h, _)| *h == hash) {
            let hit = self.cache.remove(i);
            self.detail = Some(hit.1.clone());
            self.cache.push(hit);
            self.detail_loading = false;
            return Vec::new();
        }
        self.detail = None;
        self.detail_loading = true;
        vec![LogCmd::Commit { run: self.detail_seq, root, hash }]
    }

    pub fn on_commit(&mut self, run: u64, hash: &str, res: Value) -> Vec<LogCmd> {
        if run != self.detail_seq {
            return Vec::new();
        }
        self.detail_loading = false;
        let ok = res.get("ok").and_then(Value::as_bool).unwrap_or(false);
        let unavailable = res.get("error").and_then(Value::as_str) == Some("unavailable");
        if ok || !unavailable {
            if ok {
                self.cache.retain(|(h, _)| h != hash);
                self.cache.push((hash.to_string(), res.clone()));
                if self.cache.len() > DETAIL_CACHE {
                    self.cache.remove(0);
                }
            }
            self.detail = Some(res);
        } else {
            self.detail = None;
        }
        Vec::new()
    }
}
