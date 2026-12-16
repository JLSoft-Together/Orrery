use core_vm::workspace::layout::{
    boxes, clamp_ratio, dividers, group_boxes, groups_of, leaf, leaves, map_leaves, move_pane, neighbor, parse_layout, remove_leaf, set_group_meta, set_ratio, settle_groups,
    split_leaf, strict, swap_panes, Edge, FocusDir, GroupMetaPatch, LayoutNode, Size, SplitDir,
};
use core_vm::workspace::presets::{even_layout, layout_fits, preset_allowed, preset_layout, LayoutPreset};
use core_vm::workspace::snap::{ratio_label, snap_ratio, snapped_stop};
use core_vm::workspace::stage::{follow_active, open_beside, parse_count, parse_mode, parse_pair, seg_of, stage_boxes, stage_keys, StageInput, StagePair, WsMode};

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct WsBoxDto {
    pub key: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct WsDividerDto {
    pub path: String,
    pub row: bool,
    pub ratio: f64,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub group: Option<String>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct WsGeomDto {
    pub panes: Vec<WsBoxDto>,
    pub frames: Vec<WsBoxDto>,
    pub dividers: Vec<WsDividerDto>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct WsFrameDto {
    pub project: String,
    pub name: Option<String>,
    pub tone: Option<f64>,
    pub folded: bool,
    pub keys: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct WsPairDto {
    pub left: Option<String>,
    pub right: Option<String>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct WsKeyPairDto {
    pub key: String,
    pub value: String,
}

fn parse(tree: &str) -> Option<LayoutNode> {
    let v: serde_json::Value = serde_json::from_str(tree).ok()?;
    parse_layout(&v)
}

fn dump(n: &LayoutNode) -> String {
    serde_json::to_string(n).unwrap_or_default()
}

fn edge_of(s: &str) -> Option<Edge> {
    Some(match s {
        "left" => Edge::Left,
        "right" => Edge::Right,
        "top" => Edge::Top,
        "bottom" => Edge::Bottom,
        _ => return None,
    })
}

fn box_dto(key: String, b: core_vm::workspace::layout::LBox) -> WsBoxDto {
    WsBoxDto { key, x: b.x, y: b.y, w: b.w, h: b.h }
}

fn pair_dto(p: StagePair) -> WsPairDto {
    WsPairDto { left: p.left, right: p.right }
}

#[uniffi::export]
pub fn ws_layout_leaf(key: String) -> String {
    dump(&leaf(&key))
}

#[uniffi::export]
pub fn ws_layout_valid(tree: String) -> bool {
    parse(&tree).is_some()
}

#[uniffi::export]
pub fn ws_layout_leaves(tree: String) -> Vec<String> {
    parse(&tree).map(|n| leaves(&n)).unwrap_or_default()
}

#[uniffi::export]
pub fn ws_layout_geom(tree: String) -> Option<WsGeomDto> {
    let n = parse(&tree)?;
    Some(WsGeomDto {
        panes: boxes(&n).into_iter().map(|(k, b)| box_dto(k, b)).collect(),
        frames: group_boxes(&n).into_iter().map(|(k, b)| box_dto(k, b)).collect(),
        dividers: dividers(&n)
            .into_iter()
            .map(|d| WsDividerDto { path: d.path, row: d.dir == SplitDir::Row, ratio: d.ratio, x: d.area.x, y: d.area.y, w: d.area.w, h: d.area.h, group: d.group })
            .collect(),
    })
}

#[uniffi::export]
pub fn ws_layout_frames(tree: String) -> Vec<WsFrameDto> {
    let Some(n) = parse(&tree) else { return Vec::new() };
    groups_of(&n).into_iter().map(|g| WsFrameDto { project: g.project, name: g.meta.name, tone: g.meta.tone, folded: g.meta.folded == Some(true), keys: g.keys }).collect()
}

#[uniffi::export]
pub fn ws_layout_split(tree: String, target: String, added: String, row: bool) -> String {
    match parse(&tree) {
        Some(n) => dump(&split_leaf(&n, &target, &added, if row { SplitDir::Row } else { SplitDir::Col })),
        None => tree,
    }
}

#[uniffi::export]
pub fn ws_layout_remove(tree: String, target: String) -> Option<String> {
    remove_leaf(&parse(&tree)?, &target).map(|n| dump(&n))
}

#[uniffi::export]
pub fn ws_layout_move(tree: String, src: String, target: String, edge: String) -> String {
    match (parse(&tree), edge_of(&edge)) {
        (Some(n), Some(e)) => dump(&move_pane(&n, &src, &target, e)),
        _ => tree,
    }
}

#[uniffi::export]
pub fn ws_layout_swap(tree: String, a: String, b: String) -> String {
    match parse(&tree) {
        Some(n) => dump(&swap_panes(&n, &a, &b)),
        None => tree,
    }
}

#[uniffi::export]
pub fn ws_layout_set_ratio(tree: String, path: String, ratio: f64) -> String {
    match parse(&tree) {
        Some(n) => dump(&set_ratio(&n, &path, ratio)),
        None => tree,
    }
}

#[uniffi::export]
pub fn ws_layout_even(tree: String) -> String {
    match parse(&tree) {
        Some(n) => dump(&even_layout(&n)),
        None => tree,
    }
}

#[uniffi::export]
pub fn ws_layout_rename(tree: String, pairs: Vec<WsKeyPairDto>) -> String {
    let Some(n) = parse(&tree) else { return tree };
    dump(&map_leaves(&n, &|k| pairs.iter().find(|p| p.key == k).map(|p| p.value.clone()).unwrap_or_else(|| k.to_string())))
}

#[uniffi::export]
pub fn ws_layout_neighbor(tree: String, from: String, dir: String) -> Option<String> {
    let d = match dir.as_str() {
        "left" => FocusDir::Left,
        "right" => FocusDir::Right,
        "up" => FocusDir::Up,
        "down" => FocusDir::Down,
        _ => return None,
    };
    neighbor(&parse(&tree)?, &from, d)
}

#[uniffi::export]
pub fn ws_layout_preset(name: String, keys: Vec<String>, focus: Option<String>) -> Option<String> {
    let preset = match name.as_str() {
        "one" => LayoutPreset::One,
        "cols2" => LayoutPreset::Cols2,
        "cols3" => LayoutPreset::Cols3,
        "grid2" => LayoutPreset::Grid2,
        "mainCol" => LayoutPreset::MainCol,
        "topTwo" => LayoutPreset::TopTwo,
        _ => return None,
    };
    preset_layout(preset, &keys, focus.as_deref()).map(|n| dump(&n))
}

#[uniffi::export]
pub fn ws_layout_preset_allowed(tree: String) -> bool {
    parse(&tree).is_some_and(|n| preset_allowed(&n))
}

#[uniffi::export]
pub fn ws_layout_fits(tree: String, w: f64, h: f64) -> bool {
    parse(&tree).is_none_or(|n| layout_fits(&n, Size { w, h }, None, None))
}

#[uniffi::export]
pub fn ws_layout_settle(tree: String, projects: Vec<WsKeyPairDto>) -> String {
    let Some(n) = parse(&tree) else { return tree };
    let of = |k: &str| projects.iter().find(|p| p.key == k).map(|p| p.value.clone()).unwrap_or_default();
    dump(&settle_groups(&n, &of, &strict).root)
}

#[uniffi::export]
pub fn ws_layout_set_frame(tree: String, project: String, name: Option<String>, tone: Option<f64>, folded: bool) -> String {
    let Some(n) = parse(&tree) else { return tree };
    let patch = GroupMetaPatch { name: Some(name), tone: Some(tone), folded: Some(folded.then_some(true)) };
    dump(&set_group_meta(&n, &project, &patch, &strict))
}

#[uniffi::export]
pub fn ws_ratio_clamp(ratio: f64) -> f64 {
    clamp_ratio(ratio)
}

#[uniffi::export]
pub fn ws_snap(ratio: f64, span_px: f64) -> f64 {
    snap_ratio(ratio, span_px, None, None)
}

#[uniffi::export]
pub fn ws_snapped(ratio: f64) -> bool {
    snapped_stop(ratio, None).is_some()
}

#[uniffi::export]
pub fn ws_ratio_label(ratio: f64) -> String {
    ratio_label(ratio)
}

#[uniffi::export]
pub fn ws_stage_mode(raw: Option<String>) -> String {
    match parse_mode(raw.as_deref()) {
        WsMode::Grid => "grid".to_string(),
        WsMode::Stage => "stage".to_string(),
    }
}

#[uniffi::export]
pub fn ws_stage_count(raw: Option<String>) -> u8 {
    parse_count(raw.as_deref())
}

#[uniffi::export]
pub fn ws_stage_pair(raw: Option<String>) -> WsPairDto {
    pair_dto(parse_pair(raw.as_deref()))
}

#[uniffi::export]
pub fn ws_stage_follow(left: Option<String>, right: Option<String>, active: Option<String>) -> WsPairDto {
    pair_dto(follow_active(&StagePair { left, right }, active.as_deref()))
}

#[uniffi::export]
pub fn ws_stage_open_beside(left: Option<String>, right: Option<String>, key: String, active: Option<String>) -> WsPairDto {
    pair_dto(open_beside(&StagePair { left, right }, &key, active.as_deref()))
}

#[uniffi::export]
pub fn ws_stage_keys(left: Option<String>, right: Option<String>, count: u8, active: Option<String>, keys: Vec<String>, recent: Vec<String>) -> Vec<String> {
    let pair = StagePair { left, right };
    let score = |k: &str| recent.iter().position(|r| r == k).map(|i| (recent.len() - i) as f64).unwrap_or(0.0);
    let input = StageInput { pair: &pair, count, active: active.as_deref(), keys: &keys, single: keys.len() < 2, recent: Some(&score) };
    stage_keys(&input)
}

#[uniffi::export]
pub fn ws_stage_boxes(keys: Vec<String>) -> Vec<WsBoxDto> {
    stage_boxes(&keys).into_iter().map(|(k, b)| box_dto(k, b)).collect()
}

#[uniffi::export]
pub fn ws_stage_seg(mode: String, shown: u32) -> String {
    let m = if mode == "grid" { WsMode::Grid } else { WsMode::Stage };
    match serde_json::to_value(seg_of(m, shown as usize)) {
        Ok(serde_json::Value::String(s)) => s,
        _ => "1".to_string(),
    }
}
