use super::*;

pub(super) struct Target {
    pub(super) path: String,
    pub(super) item: Item,
    pub(super) member: Option<Member>,
}

pub struct Service<D: Deps> {
    pub deps: D,
    pub(super) providers: Vec<Provider>,
    pub(super) system: Option<SysDeps>,
    pub(super) sdk: Option<SdkDeps>,
    pub(super) docker: Option<DockerDeps>,
    pub(super) abort: Mutex<Option<Arc<AtomicBool>>>,
    pub(super) deleting: AtomicBool,
    pub(super) last: Mutex<HashMap<String, Item>>,
    pub(super) members: Mutex<HashMap<String, Vec<Member>>>,
}

pub(super) fn reason_of(code: &str) -> String {
    code.to_owned()
}

impl<D: Deps> Service<D> {
    pub fn new(deps: D, system: Option<SysDeps>, sdk: Option<SdkDeps>, docker: Option<DockerDeps>) -> Self {
        let plat = deps.plat();
        let mut base = dev_providers();
        if sdk.is_some() {
            base.extend(sdk_providers());
        }
        if docker.is_some() {
            base.push(docker_provider());
        }
        if system.is_some() {
            base.extend(system_providers());
        }
        let providers = base.into_iter().filter(|p| p.platforms.contains(&plat)).collect();
        Service { deps, providers, system, sdk, docker, abort: Mutex::new(None), deleting: AtomicBool::new(false), last: Mutex::new(HashMap::new()), members: Mutex::new(HashMap::new()) }
    }

    pub(super) fn plat(&self) -> Plat {
        self.deps.plat()
    }

    pub(super) fn key(&self, p: &str) -> String {
        let n = guard::normalize(p, self.plat());
        if self.plat() == Plat::Linux {
            n
        } else {
            n.to_lowercase()
        }
    }

    pub fn categories(&self) -> Value {
        json!(self
            .providers
            .iter()
            .map(|p| json!({ "id": p.id, "group": p.group, "preselect": p.preselect, "titleKey": format!("diskClean.cat.{}.title", p.id), "hintKey": format!("diskClean.cat.{}.hint", p.id) }))
            .collect::<Vec<_>>())
    }

    pub fn scanning(&self) -> bool {
        lock(&self.abort).is_some()
    }

    pub fn cancel(&self) -> bool {
        match lock(&self.abort).as_ref() {
            Some(a) => {
                a.store(true, Ordering::SeqCst);
                true
            }
            None => false,
        }
    }

    pub fn clean_roots(&self, raw: &[String]) -> Vec<String> {
        let plat = self.plat();
        let home = self.deps.home();
        let mut ok = Vec::new();
        for r in raw {
            if !guard::is_absolute(r, plat) {
                continue;
            }
            let abs = guard::normalize(r, plat);
            if refused_root(&abs, &home, plat) {
                continue;
            }
            match lstat(&abs) {
                Some(m) if m.is_dir() && !is_link(&m) => ok.push(abs),
                _ => {}
            }
        }
        guard::top_level(&ok, plat)
    }

    pub(super) fn open_list(&self, from_page: &[String]) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for p in self.deps.open_now().into_iter().chain(from_page.iter().cloned()) {
            if !p.is_empty() && !out.iter().any(|o| self.key(o) == self.key(&p)) {
                out.push(p);
            }
        }
        out
    }

    pub(super) fn begin_scan(&self) -> Option<Arc<AtomicBool>> {
        let mut a = lock(&self.abort);
        if a.is_some() || self.deleting.load(Ordering::SeqCst) {
            return None;
        }
        let flag = Arc::new(AtomicBool::new(false));
        *a = Some(flag.clone());
        Some(flag)
    }
}
