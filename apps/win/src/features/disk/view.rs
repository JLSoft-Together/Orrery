use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{InputEvent, TextInput};
use crate::vm::channels::{self, ChannelEvent, Load};
use crate::vm::disk_dto::{self as dd, DiskChildren, DiskDeleteResult, DiskProgress, DiskSearchResult, DiskStatus, DiskVolume, SearchQuery};
use gpui::{AppContext, Context, Entity, Subscription};
use std::collections::BTreeSet;

pub const CHILD_LIMIT: u32 = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiskTool {
    Clean,
    Dupes,
    Apps,
    Move,
    Snapshots,
    Organize,
    AgentData,
}

impl DiskTool {
    pub const ALL: [DiskTool; 7] = [DiskTool::Clean, DiskTool::Dupes, DiskTool::Apps, DiskTool::Move, DiskTool::Snapshots, DiskTool::Organize, DiskTool::AgentData];

    pub fn key(self) -> &'static str {
        match self {
            DiskTool::Clean => "disk.clean.title",
            DiskTool::Dupes => "disk.dupes.title",
            DiskTool::Apps => "disk.apps.title",
            DiskTool::Move => "disk.move.title",
            DiskTool::Snapshots => "disk.snap.title",
            DiskTool::Organize => "disk.organize.title",
            DiskTool::AgentData => "disk.agent.title",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            DiskTool::Clean => "disk-tool-clean",
            DiskTool::Dupes => "disk-tool-dupes",
            DiskTool::Apps => "disk-tool-apps",
            DiskTool::Move => "disk-tool-move",
            DiskTool::Snapshots => "disk-tool-snap",
            DiskTool::Organize => "disk-tool-organize",
            DiskTool::AgentData => "disk-tool-agent",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiskEvent {
    Open(DiskTool),
}

impl gpui::EventEmitter<DiskEvent> for DiskView {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiskMode {
    List,
    Map,
    Sun,
}

pub struct DiskView {
    pub(super) volumes: Load<Vec<DiskVolume>>,
    pub(super) status: Load<DiskStatus>,
    pub(super) path: Option<String>,
    pub(super) children: Load<DiskChildren>,
    pub(super) selected: BTreeSet<String>,
    pub(super) mode: DiskMode,
    pub(super) search: Entity<TextInput>,
    pub(super) query: String,
    pub(super) results: Load<DiskSearchResult>,
    pub(super) progress: Option<DiskProgress>,
    pub(super) deleted: Option<DiskDeleteResult>,
    pub(super) busy: bool,
    pub(super) sun_kids: std::collections::HashMap<String, Vec<crate::vm::disk_fmt::DiskEntry>>,
    pub(super) sun_hover: Option<usize>,
    pub(super) sun_loading: std::collections::HashSet<String>,
    _subs: Vec<Subscription>,
}

impl DiskView {
    pub fn new(cx: &mut Context<Self>) -> DiskView {
        let search = cx.new(|cx| TextInput::new(t(cx, "disk.search"), Some(Icon::Search), cx));
        let mut subs = vec![cx.subscribe(&search, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => this.set_query(q, cx),
        })];
        if let Some(bus) = channels::bus(cx) {
            subs.push(cx.subscribe(&bus, |this, _, ev: &ChannelEvent, cx| this.on_event(ev, cx)));
        }
        let mut v = DiskView {
            volumes: Load::Idle,
            status: Load::Idle,
            path: None,
            children: Load::Idle,
            selected: BTreeSet::new(),
            mode: DiskMode::List,
            search,
            query: String::new(),
            results: Load::Idle,
            progress: None,
            deleted: None,
            busy: false,
            sun_kids: std::collections::HashMap::new(),
            sun_hover: None,
            sun_loading: std::collections::HashSet::new(),
            _subs: subs,
        };
        v.reload(cx);
        v
    }

    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    pub fn children(&self) -> &Load<DiskChildren> {
        &self.children
    }

    pub fn volumes(&self) -> &Load<Vec<DiskVolume>> {
        &self.volumes
    }

    pub fn selected(&self) -> &BTreeSet<String> {
        &self.selected
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.volumes = Load::Loading;
        channels::request(cx, "ccm:diskmap-volumes", Vec::new(), |this, r, cx| {
            this.volumes = Load::from_reply(r, dd::parse_volumes);
            if this.path.is_none()
                && let Some(v) = this.volumes.ready().and_then(|v| v.first())
            {
                let m = v.mount.clone();
                this.open(&m, cx);
            }
            cx.notify();
        });
        self.reload_status(cx);
        if let Some(p) = self.path.clone() {
            self.open(&p, cx);
        }
    }

    fn reload_status(&mut self, cx: &mut Context<Self>) {
        channels::request(cx, "ccm:diskmap-status", Vec::new(), |this, r, cx| {
            this.status = Load::from_reply(r, dd::parse_status);
            cx.notify();
        });
    }

    pub fn open(&mut self, path: &str, cx: &mut Context<Self>) {
        self.path = Some(path.to_owned());
        self.children = Load::Loading;
        self.sun_kids.clear();
        self.sun_loading.clear();
        self.sun_hover = None;
        self.selected.clear();
        let args = dd::children_args(path, "size", CHILD_LIMIT);
        channels::request(cx, "ccm:diskmap-children", args.as_array().cloned().unwrap_or_default(), |this, r, cx| {
            this.children = match r {
                Ok(v) => dd::parse_children(&v).map_or(Load::Ready(DiskChildren::default()), Load::Ready),
                Err(e) => Load::Failed(e),
            };
            if this.mode == DiskMode::Sun {
                this.load_sun_kids(cx);
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn up(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = self.path.as_deref().and_then(crate::vm::disk_fmt::parent_path) {
            self.open(&p, cx);
        }
    }

    pub fn set_mode(&mut self, mode: DiskMode, cx: &mut Context<Self>) {
        self.mode = mode;
        if mode == DiskMode::Sun {
            self.load_sun_kids(cx);
        }
        cx.notify();
    }

    pub fn toggle(&mut self, path: &str, cx: &mut Context<Self>) {
        if !self.selected.remove(path) {
            self.selected.insert(path.to_owned());
        }
        cx.notify();
    }

    pub fn set_query(&mut self, q: &str, cx: &mut Context<Self>) {
        self.query = q.trim().to_owned();
        if self.query.chars().count() < 2 {
            self.results = Load::Idle;
            cx.notify();
            return;
        }
        self.results = Load::Loading;
        let query = SearchQuery { query: Some(self.query.clone()), limit: 200, ..Default::default() };
        let args = dd::search_args(&query);
        let asked = self.query.clone();
        channels::request(cx, "ccm:diskmap-search", args.as_array().cloned().unwrap_or_default(), move |this, r, cx| {
            if this.query == asked {
                this.results = Load::from_reply(r, dd::parse_search);
                cx.notify();
            }
        });
        cx.notify();
    }

    pub fn scan(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.path.clone() else { return };
        self.progress = Some(DiskProgress::default());
        let args = dd::scan_args(&[root], "balanced", &[]);
        channels::request(cx, "ccm:diskmap-scan", args.as_array().cloned().unwrap_or_default(), |this, r, cx| {
            if r.is_err() {
                this.progress = None;
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn cancel_scan(&mut self, cx: &mut Context<Self>) {
        channels::request(cx, "ccm:diskmap-cancel", Vec::new(), |_, _, _| {});
    }

    pub fn delete(&mut self, permanent: bool, cx: &mut Context<Self>) {
        if self.selected.is_empty() || self.busy {
            return;
        }
        self.busy = true;
        let paths: Vec<String> = self.selected.iter().cloned().collect();
        let args = dd::delete_args(&paths, permanent);
        channels::request(cx, "ccm:diskmap-delete", args.as_array().cloned().unwrap_or_default(), |this, r, cx| {
            this.busy = false;
            if let Ok(v) = r {
                let res = dd::parse_delete(&v);
                for d in &res.done {
                    this.selected.remove(&d.path);
                }
                this.deleted = Some(res);
                if let Some(p) = this.path.clone() {
                    this.open(&p, cx);
                }
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn reveal(&mut self, path: &str, cx: &mut Context<Self>) {
        channels::request(cx, "ccm:diskmap-reveal", vec![serde_json::json!(path)], |_, _, _| {});
    }

    fn on_event(&mut self, ev: &ChannelEvent, cx: &mut Context<Self>) {
        match ev.name.as_str() {
            "ccm:diskmap-progress" => self.progress = Some(dd::parse_progress(&ev.payload)),
            "ccm:diskmap-done" => {
                self.progress = None;
                self.reload_status(cx);
                if let Some(p) = self.path.clone() {
                    self.open(&p, cx);
                }
            }
            _ => return,
        }
        cx.notify();
    }
}
