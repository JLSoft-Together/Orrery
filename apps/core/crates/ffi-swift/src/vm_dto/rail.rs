use host_core::facade::{
    RailCheckoutHead, RailDelta, RailFrame, RailGroup, RailGroupProject, RailHead, RailItem, RailPeer, RailRow,
};

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RailPeerDto {
    pub dir: String,
    pub kind: String,
    pub other: Option<String>,
    pub name: String,
    pub inside: bool,
    pub peers: f64,
    pub n: f64,
    pub at: f64,
    pub until: f64,
}

impl From<&RailPeer> for RailPeerDto {
    fn from(p: &RailPeer) -> Self {
        RailPeerDto { dir: word!(&p.dir), kind: word!(&p.kind), other: p.other.clone(), name: p.name.clone(), inside: p.inside, peers: p.peers, n: p.n, at: p.at, until: p.until }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RailRowDto {
    pub key: String,
    pub pane_key: String,
    pub tab_key: String,
    pub kind: String,
    pub preset: String,
    pub agent: String,
    pub task: Option<String>,
    pub ordinal: String,
    pub state: String,
    pub subagents: f64,
    pub run: Option<String>,
    pub since: f64,
    pub focused: bool,
    pub tab_active: bool,
    pub group: Option<String>,
    pub twin: Option<String>,
    pub peer: Option<RailPeerDto>,
    pub project: Option<String>,
    pub sub: Option<String>,
}

impl From<&RailRow> for RailRowDto {
    fn from(r: &RailRow) -> Self {
        RailRowDto {
            key: r.key.clone(),
            pane_key: r.pane_key.clone(),
            tab_key: r.tab_key.clone(),
            kind: word!(&r.kind),
            preset: r.preset.clone(),
            agent: r.agent.clone(),
            task: r.task.clone(),
            ordinal: r.ordinal.clone(),
            state: r.state.as_str().to_owned(),
            subagents: r.subagents,
            run: r.run.as_ref().map(|x| word!(x)),
            since: r.since,
            focused: r.focused,
            tab_active: r.tab_active,
            group: r.group.clone(),
            twin: r.twin.clone(),
            peer: r.peer.as_ref().map(RailPeerDto::from),
            project: r.project.clone(),
            sub: r.sub.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RailGroupProjectDto {
    pub key: String,
    pub name: String,
    pub tone: f64,
    pub count: u32,
}

impl From<&RailGroupProject> for RailGroupProjectDto {
    fn from(p: &RailGroupProject) -> Self {
        RailGroupProjectDto { key: p.key.clone(), name: p.name.clone(), tone: p.tone, count: p.count as u32 }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RailGroupDto {
    pub key: String,
    pub tab_key: String,
    pub title: String,
    pub named: bool,
    pub count: u32,
    pub state: String,
    pub subagents: f64,
    pub folded: bool,
    pub tab_active: bool,
    pub focused: bool,
    pub pane_keys: Vec<String>,
    pub lead: Option<String>,
    pub peer: Option<RailPeerDto>,
    pub projects: Option<Vec<RailGroupProjectDto>>,
}

impl From<&RailGroup> for RailGroupDto {
    fn from(g: &RailGroup) -> Self {
        RailGroupDto {
            key: g.key.clone(),
            tab_key: g.tab_key.clone(),
            title: g.title.clone(),
            named: g.named,
            count: g.count as u32,
            state: g.state.as_str().to_owned(),
            subagents: g.subagents,
            folded: g.folded,
            tab_active: g.tab_active,
            focused: g.focused,
            pane_keys: g.pane_keys.clone(),
            lead: g.lead.clone(),
            peer: g.peer.as_ref().map(RailPeerDto::from),
            projects: g.projects.as_ref().map(|l| l.iter().map(RailGroupProjectDto::from).collect()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RailItemDto {
    pub key: String,
    pub kind: String,
    pub row: Option<RailRowDto>,
    pub group: Option<RailGroupDto>,
    pub project: Option<RailGroupProjectDto>,
}

impl From<&RailItem> for RailItemDto {
    fn from(i: &RailItem) -> Self {
        match i {
            RailItem::Group { key, group } => RailItemDto { key: key.clone(), kind: "group".into(), row: None, group: Some(group.into()), project: None },
            RailItem::Sub { key, project, group } => RailItemDto { key: key.clone(), kind: "sub".into(), row: None, group: Some(group.into()), project: Some(project.into()) },
            RailItem::Row { key, row, group } => RailItemDto { key: key.clone(), kind: "row".into(), row: Some(row.as_ref().into()), group: group.as_ref().map(RailGroupDto::from), project: None },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RailCheckoutDto {
    pub key: String,
    pub path: Option<String>,
    pub branch: Option<String>,
    pub worktree: bool,
    pub folder: bool,
    pub primary: bool,
    pub active: bool,
    pub items: Vec<String>,
}

impl From<&RailCheckoutHead> for RailCheckoutDto {
    fn from(k: &RailCheckoutHead) -> Self {
        RailCheckoutDto { key: k.key.clone(), path: k.path.clone(), branch: k.branch.clone(), worktree: k.worktree, folder: k.folder, primary: k.primary, active: k.active, items: k.items.clone() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RailHeadDto {
    pub key: String,
    pub name: String,
    pub root: Option<String>,
    pub live: bool,
    pub active: bool,
    pub needs: u32,
    pub failed: u32,
    pub tab_keys: Vec<String>,
    pub history: Vec<String>,
    pub checkouts: Vec<RailCheckoutDto>,
}

impl From<&RailHead> for RailHeadDto {
    fn from(h: &RailHead) -> Self {
        RailHeadDto {
            key: h.key.clone(),
            name: h.name.clone(),
            root: h.root.clone(),
            live: h.live,
            active: h.active,
            needs: h.needs as u32,
            failed: h.failed as u32,
            tab_keys: h.tab_keys.clone(),
            history: h.history.clone(),
            checkouts: h.checkouts.iter().map(RailCheckoutDto::from).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RailDeltaDto {
    pub upserted: Vec<RailItemDto>,
    pub removed: Vec<String>,
    pub order: Option<Vec<String>>,
}

impl From<&RailDelta> for RailDeltaDto {
    fn from(d: &RailDelta) -> Self {
        RailDeltaDto { upserted: d.upserted.iter().map(RailItemDto::from).collect(), removed: d.removed.clone(), order: d.order.clone() }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RailFrameDto {
    pub heads: Option<Vec<RailHeadDto>>,
    pub delta: RailDeltaDto,
}

impl From<&RailFrame> for RailFrameDto {
    fn from(r: &RailFrame) -> Self {
        RailFrameDto { heads: r.heads.as_ref().map(|l| l.iter().map(RailHeadDto::from).collect()), delta: (&r.delta).into() }
    }
}
