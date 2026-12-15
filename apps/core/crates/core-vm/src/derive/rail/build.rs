use std::collections::{HashMap, HashSet};

use super::model::{CheckoutTag, RailCheckout, RailCluster, RailGroup, RailGroupProject, RailPeer, RailRow, RailSession, RailState, RepoFacts, RowKind, RunBadge};
use super::order::{apply_order, project_tone};
use super::{group_state, is_peer_news, latest_peer, needs_user, pane_state, plain_lines, run_state};
use crate::entities::{dir_key, parse_ms};
use crate::workspace::layout::{groups_of, leaves};
use crate::workspace::{folder_name, primary_pane_key, project_of, tab_project, tab_title, Pane, PaneKind, Tab};

pub type RunOf<'a> = &'a dyn Fn(&Pane) -> Option<RunBadge>;
pub type PeerOf<'a> = &'a dyn Fn(&Pane) -> Option<RailPeer>;

pub struct RailInput<'a> {
    pub tabs: &'a [Tab],
    pub panes: &'a [Pane],
    pub active_key: Option<&'a str>,
    pub session_of: &'a dyn Fn(&Pane) -> Option<RailSession>,
    pub facts_of: &'a dyn Fn(&str, bool) -> Option<RepoFacts>,
    pub label_of: &'a dyn Fn(&Pane) -> String,
    pub tab_title_of: Option<&'a dyn Fn(&Tab) -> String>,
    pub agent_label: &'a dyn Fn(&str) -> String,
    pub run_of: Option<RunOf<'a>>,
    pub peer_of: Option<PeerOf<'a>>,
    pub history: &'a [String],
    pub order: &'a [String],
}

struct Place {
    cluster_key: String,
    alias: Option<String>,
    name: String,
    root: Option<String>,
    checkout: Option<String>,
    facts: Option<RepoFacts>,
}

fn place_of(dir: Option<&str>, facts_of: &dyn Fn(&str) -> Option<RepoFacts>) -> Place {
    let Some(dir) = dir.filter(|d| !d.is_empty()) else {
        return Place { cluster_key: "home".into(), alias: None, name: String::new(), root: None, checkout: None, facts: None };
    };
    let facts = facts_of(dir);
    let provisional = project_of(Some(dir)).unwrap_or_else(|| dir.to_string());
    let alias = format!("plain:{}", dir_key(&provisional));
    match facts {
        None => Place { cluster_key: alias, alias: None, name: folder_name(&provisional), root: Some(provisional), checkout: Some(dir.to_string()), facts: None },
        Some(f) => {
            let root = f.main.clone().unwrap_or_else(|| f.top.clone());
            Place { cluster_key: f.key.clone(), alias: Some(alias), name: folder_name(&root), root: Some(root), checkout: Some(f.top.clone()), facts: Some(f) }
        }
    }
}

pub fn group_tone(dir: &str, facts_of: &dyn Fn(&str, bool) -> Option<RepoFacts>, tone: Option<f64>) -> f64 {
    tone.unwrap_or_else(|| {
        let key = if dir.is_empty() { "home".to_string() } else { place_of(Some(dir), &|d| facts_of(d, false)).cluster_key };
        f64::from(project_tone(&key))
    })
}

fn tag_of(place: &Place) -> Option<CheckoutTag> {
    let f = place.facts.as_ref()?;
    place.checkout.as_ref()?;
    if !f.repo {
        return Some(CheckoutTag::Folder);
    }
    match &f.main {
        Some(main) if !main.is_empty() && dir_key(main) != dir_key(&f.top) => Some(CheckoutTag::Worktree),
        _ => None,
    }
}

fn new_checkout(place: &Place, key: String) -> RailCheckout {
    let tag = tag_of(place);
    RailCheckout { key, path: place.checkout.clone(), branch: None, tag, primary: tag != Some(CheckoutTag::Worktree), active: false, rows: Vec::new(), groups: Vec::new() }
}

fn time(iso: Option<&str>, fallback: f64) -> f64 {
    let n = iso.filter(|s| !s.is_empty()).map_or(f64::NAN, parse_ms);
    if n.is_finite() {
        n
    } else {
        fallback
    }
}

fn mark_twins(rows: &mut [RailRow]) {
    let firsts: Vec<String> = rows.iter().map(|r| plain_lines(r.kind, &r.agent, r.task.as_deref(), &r.ordinal, "").first).collect();
    let mut claimed: HashSet<String> = firsts.iter().cloned().collect();
    let mut same: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        if r.kind == RowKind::Agent {
            continue;
        }
        match same.iter_mut().find(|(f, _)| *f == firsts[i]) {
            Some((_, list)) => list.push(i),
            None => same.push((firsts[i].clone(), vec![i])),
        }
    }
    for (first, list) in same {
        if list.len() < 2 {
            continue;
        }
        let dirs: Vec<Option<String>> = list.iter().map(|&i| if rows[i].pane.is_term() { rows[i].pane.work_cwd().filter(|d| !d.is_empty()).map(folder_name) } else { None }).collect();
        let distinct: HashSet<String> = dirs.iter().flatten().map(|d| d.to_lowercase()).collect();
        if dirs.iter().all(|d| d.as_deref().is_some_and(|d| !d.is_empty() && d != first)) && distinct.len() == dirs.len() {
            for (n, &i) in list.iter().enumerate() {
                rows[i].twin = dirs[n].as_ref().map(|d| format!("- {d}"));
            }
            continue;
        }
        let mut n = 2;
        for &i in &list[1..] {
            while claimed.contains(&format!("{first} {n}")) {
                n += 1;
            }
            rows[i].twin = Some(n.to_string());
            claimed.insert(format!("{first} {n}"));
            n += 1;
        }
    }
}

fn lead_of(rows: &[RailRow], state: RailState) -> Option<String> {
    let mut lead: Option<&RailRow> = None;
    for r in rows {
        if r.state == state && lead.is_none_or(|l| r.since < l.since) {
            lead = Some(r);
        }
    }
    lead.map(|r| r.pane_key.clone())
}

struct Extras {
    peer: Option<RailPeer>,
    project: Option<String>,
    sub: Option<String>,
}

pub fn build_rail(input: &RailInput) -> Vec<RailCluster> {
    let by_key: HashMap<&str, &Pane> = input.panes.iter().map(|p| (p.key.as_str(), p)).collect();
    let pane_of = |k: &str| by_key.get(k).copied();
    let live_facts = |d: &str| (input.facts_of)(d, false);
    let active_tab = input.active_key.and_then(|a| input.tabs.iter().position(|t| leaves(&t.root).iter().any(|k| k == a)));
    let mut clusters: Vec<RailCluster> = Vec::new();
    let mut taken: HashMap<String, HashSet<String>> = HashMap::new();

    for (ti, tab) in input.tabs.iter().enumerate() {
        let place = place_of(tab_project(tab, &pane_of).as_deref(), &live_facts);
        let ci = match clusters.iter().position(|c| c.key == place.cluster_key) {
            Some(i) => i,
            None => {
                clusters.push(RailCluster {
                    key: place.cluster_key.clone(),
                    aliases: Vec::new(),
                    name: place.name.clone(),
                    root: place.root.clone(),
                    live: true,
                    active: false,
                    needs: 0,
                    failed: 0,
                    checkouts: Vec::new(),
                    tab_keys: Vec::new(),
                    history: Vec::new(),
                    peer: None,
                });
                clusters.len() - 1
            }
        };
        let cluster = &mut clusters[ci];
        if let Some(alias) = &place.alias {
            if !cluster.aliases.contains(alias) {
                cluster.aliases.push(alias.clone());
            }
        }
        cluster.tab_keys.push(tab.key.clone());
        let co_key = place.checkout.as_deref().filter(|c| !c.is_empty()).map_or_else(|| "home".to_string(), dir_key);
        let ki = match cluster.checkouts.iter().position(|c| c.key == co_key) {
            Some(i) => i,
            None => {
                cluster.checkouts.push(new_checkout(&place, co_key.clone()));
                cluster.checkouts.len() - 1
            }
        };
        let tab_active = Some(ti) == active_tab;
        if tab_active {
            cluster.active = true;
            cluster.checkouts[ki].active = true;
        }
        let checkout = &mut cluster.checkouts[ki];
        let claimed = taken.entry(co_key).or_default();
        let mut claim = |prefix: &str, base: &str| -> String {
            let mut w = base.to_string();
            let mut n = 2;
            while claimed.contains(&format!("{prefix}{w}")) {
                w = format!("{base} {n}");
                n += 1;
            }
            claimed.insert(format!("{prefix}{w}"));
            w
        };
        let keys = leaves(&tab.root);
        let layout_groups = groups_of(&tab.root);
        let mixed = layout_groups.len() > 1;
        let mut sub_of: HashMap<&str, &str> = HashMap::new();
        for g in &layout_groups {
            for k in &g.keys {
                sub_of.insert(k.as_str(), g.project.as_str());
            }
        }
        let members: Vec<&Pane> = keys.iter().filter_map(|k| pane_of(k)).filter(|p| p.is_term() || p.kind == Some(PaneKind::Run)).collect();
        let grouped = members.len() >= 2 || (mixed && !members.is_empty());
        let group = grouped.then(|| format!("group:{}", tab.key));
        let shown: Vec<&Pane> = if grouped { members.clone() } else { members.iter().copied().filter(|p| p.kind == Some(PaneKind::Run) || p.preset_now() != "shell").collect() };
        let named: Option<String> = if !grouped && shown.len() == 1 { tab.name.clone() } else { None };
        let title_of = || match input.tab_title_of {
            Some(f) => f(tab),
            None => tab_title(tab, &pane_of, input.label_of),
        };
        let extras_of = |pane: &Pane| -> Extras {
            let peer = if pane.is_term() { input.peer_of.and_then(|f| f(pane)) } else { None };
            let sub = if mixed { sub_of.get(pane.key.as_str()).map(|s| s.to_string()) } else { None };
            let project = if sub.is_none() { pane.project.as_deref().filter(|p| !p.is_empty()).map(folder_name) } else { None };
            Extras { peer, project, sub }
        };
        let row = |key: String, pane: &Pane, kind: RowKind, preset: String, agent: String, task: Option<String>, ordinal: String, state: RailState, subagents: f64, run: Option<RunBadge>, since: f64, focused: bool, group: Option<String>| {
            let x = extras_of(pane);
            RailRow {
                key,
                pane_key: pane.key.clone(),
                tab_key: tab.key.clone(),
                kind,
                pane: pane.clone(),
                preset,
                agent,
                task,
                ordinal,
                state,
                subagents,
                run,
                since,
                focused,
                tab_active,
                group,
                twin: None,
                peer: x.peer,
                project: x.project,
                sub: x.sub,
            }
        };
        let first = checkout.rows.len();
        for pane in &shown {
            let focused = tab_active && Some(pane.key.as_str()) == input.active_key;
            if pane.kind == Some(PaneKind::Run) {
                let run = input.run_of.and_then(|f| f(pane));
                let label = named.clone().unwrap_or_else(|| (input.label_of)(pane));
                let since = pane.focused_at.unwrap_or(0.0);
                checkout.rows.push(row(pane.key.clone(), pane, RowKind::Other, pane.preset.clone(), label.clone(), None, label, run_state(run), 0.0, run, since, focused, group.clone()));
                continue;
            }
            let session = (input.session_of)(pane);
            if checkout.branch.is_none() {
                checkout.branch = session.as_ref().and_then(|s| s.branch.clone()).or_else(|| pane.branch.clone());
            }
            let subagents = session.as_ref().map_or(0.0, |s| s.subagents);
            let since = time(session.as_ref().and_then(|s| s.since.as_deref()), pane.focused_at.unwrap_or(0.0));
            let preset = pane.preset_now().to_string();
            let state = pane_state(pane, session.as_ref());
            if preset == "shell" {
                let shell = (input.agent_label)("shell");
                let task = (input.label_of)(pane);
                checkout.rows.push(row(pane.key.clone(), pane, RowKind::Shell, preset, shell.clone(), Some(task), shell, state, subagents, None, since, focused, group.clone()));
                continue;
            }
            let agent = (input.agent_label)(&preset);
            let task = named.clone().or_else(|| session.as_ref().map(|s| s.title.clone()).filter(|t| !t.is_empty()));
            let prefix = match task.as_deref() {
                Some(t) if !t.is_empty() => format!("{t}, "),
                _ => String::new(),
            };
            let ordinal = claim(&prefix, &agent);
            checkout.rows.push(row(pane.key.clone(), pane, RowKind::Agent, preset, agent, task, ordinal, state, subagents, None, since, focused, group.clone()));
        }
        if let Some(gkey) = &group {
            let mut rows: Vec<RailRow> = checkout.rows[first..].to_vec();
            let states: Vec<RailState> = rows.iter().map(|r| r.state).collect();
            let state = group_state(&states);
            let peer = if rows.iter().any(|r| needs_user(r.state)) { None } else { latest_peer(rows.iter().map(|r| r.peer.as_ref()), &|_| true).cloned() };
            let projects: Option<Vec<RailGroupProject>> = mixed.then(|| {
                layout_groups
                    .iter()
                    .map(|g| RailGroupProject {
                        key: g.project.clone(),
                        name: g.meta.name.clone().filter(|n| !n.is_empty()).unwrap_or_else(|| if g.project.is_empty() { String::new() } else { folder_name(&g.project) }),
                        tone: group_tone(&g.project, input.facts_of, g.meta.tone),
                        count: rows.iter().filter(|r| r.sub.as_deref() == Some(g.project.as_str())).count(),
                    })
                    .collect()
            });
            if projects.is_some() {
                let rank = |r: &RailRow| layout_groups.iter().position(|g| r.sub.as_deref() == Some(g.project.as_str())).map_or(-1, |i| i as i64);
                rows.sort_by_key(rank);
                checkout.rows.truncate(first);
                checkout.rows.extend(rows.iter().cloned());
            }
            let title = match &tab.name {
                Some(n) => n.clone(),
                None => match &projects {
                    Some(ps) => ps.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(" + "),
                    None => title_of(),
                },
            };
            let focused = tab_active && input.active_key.is_some_and(|a| !a.is_empty() && keys.iter().any(|k| k == a));
            checkout.groups.push(RailGroup {
                key: gkey.clone(),
                tab_key: tab.key.clone(),
                title,
                named: tab.name.as_deref().is_some_and(|n| !n.is_empty()),
                count: rows.len(),
                state,
                subagents: rows.iter().map(|r| r.subagents).sum(),
                folded: tab.folded == Some(true),
                tab_active,
                focused,
                pane_keys: rows.iter().map(|r| r.pane_key.clone()).collect(),
                lead: lead_of(&rows, state),
                peer,
                projects,
            });
        }
        if shown.is_empty() {
            let Some(primary) = pane_of(&primary_pane_key(&tab.root, &pane_of)) else { continue };
            if checkout.branch.is_none() {
                checkout.branch = primary.branch.clone();
            }
            let label = title_of();
            let state = if primary.is_term() { pane_state(primary, None) } else { RailState::Idle };
            let mut r = row(format!("tab:{}", tab.key), primary, RowKind::Other, primary.preset.clone(), label.clone(), None, label, state, 0.0, None, primary.focused_at.unwrap_or(0.0), tab_active, None);
            r.pane_key = tab.focus.clone();
            checkout.rows.push(r);
        }
    }

    for c in &mut clusters {
        c.checkouts.sort_by_key(|k| !k.primary);
        for k in &mut c.checkouts {
            mark_twins(&mut k.rows);
        }
        let rows: Vec<&RailRow> = c.checkouts.iter().flat_map(|k| &k.rows).collect();
        c.needs = rows.iter().filter(|r| needs_user(r.state)).count();
        c.failed = rows.iter().filter(|r| r.state == RailState::Failed).count();
        c.peer = latest_peer(rows.iter().map(|r| r.peer.as_ref()), &|p| is_peer_news(Some(p))).cloned();
    }

    let history_facts = |d: &str| (input.facts_of)(d, true);
    let mut remembered: Vec<RailCluster> = Vec::new();
    for dir in input.history {
        let place = place_of(Some(dir), &history_facts);
        let owner = clusters.iter_mut().find(|c| c.key == place.cluster_key || place.alias.as_ref().is_some_and(|a| !a.is_empty() && c.aliases.contains(a)));
        if let Some(o) = owner {
            o.history.push(dir.clone());
            continue;
        }
        let ri = match remembered.iter().position(|r| r.key == place.cluster_key) {
            Some(i) => i,
            None => {
                remembered.push(RailCluster {
                    key: place.cluster_key.clone(),
                    aliases: place.alias.iter().filter(|a| !a.is_empty()).cloned().collect(),
                    name: place.name.clone(),
                    root: place.root.clone(),
                    live: false,
                    active: false,
                    needs: 0,
                    failed: 0,
                    checkouts: Vec::new(),
                    tab_keys: Vec::new(),
                    history: Vec::new(),
                    peer: None,
                });
                remembered.len() - 1
            }
        };
        let r = &mut remembered[ri];
        r.history.push(dir.clone());
        if let Some(co) = place.checkout.as_deref().filter(|c| !c.is_empty()) {
            let key = dir_key(co);
            if !r.checkouts.iter().any(|k| k.key == key) {
                r.checkouts.push(new_checkout(&place, key));
            }
        }
    }
    clusters.extend(remembered);
    apply_order(clusters, input.order)
}
