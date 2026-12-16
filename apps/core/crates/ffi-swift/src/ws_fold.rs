use core_vm::workspace::layout::{fold_layout, folded_keys, groups_of, parse_layout, LayoutNode, Size};

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct WsFoldDto {
    pub tree: String,
    pub locked: Vec<String>,
    pub folded_keys: Vec<String>,
    pub shut: Vec<String>,
}

fn parse(tree: &str) -> Option<LayoutNode> {
    let v: serde_json::Value = serde_json::from_str(tree).ok()?;
    parse_layout(&v)
}

#[uniffi::export]
pub fn ws_layout_fold(tree: String, w: f64, h: f64, strip_w: f64, strip_h: f64) -> Option<WsFoldDto> {
    let n = parse(&tree)?;
    let folded = fold_layout(&n, Size { w, h }, Size { w: strip_w, h: strip_h });
    let shut = groups_of(&folded.root).into_iter().filter(|g| g.meta.folded == Some(true)).map(|g| g.project).collect();
    Some(WsFoldDto { tree: serde_json::to_string(&folded.root).ok()?, locked: folded.locked, folded_keys: folded_keys(&n), shut })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ws_geom::{ws_layout_geom, ws_layout_leaf, ws_layout_set_frame, ws_layout_settle, ws_layout_split, WsKeyPairDto};

    fn framed() -> String {
        let t = ws_layout_split(ws_layout_leaf("a".into()), "a".into(), "b".into(), true);
        let projects = vec![WsKeyPairDto { key: "a".into(), value: "/x".into() }, WsKeyPairDto { key: "b".into(), value: "/y".into() }];
        ws_layout_settle(t, projects)
    }

    #[test]
    fn fold_shrinks_folded_group_to_strip() {
        let t = ws_layout_set_frame(framed(), "/x".into(), None, None, true);
        let f = ws_layout_fold(t, 1000.0, 600.0, 36.0, 34.0).unwrap();
        assert_eq!(f.folded_keys, vec!["a".to_string()]);
        assert_eq!(f.shut, vec!["/x".to_string()]);
        assert_eq!(f.locked, vec![String::new()]);
        let geom = ws_layout_geom(f.tree).unwrap();
        let a = geom.frames.iter().find(|b| b.key == "/x").unwrap();
        assert!((a.w * 1000.0 - 36.0).abs() < 1.0);
    }

    #[test]
    fn fold_is_noop_without_folded_groups() {
        let f = ws_layout_fold(framed(), 1000.0, 600.0, 36.0, 34.0).unwrap();
        assert!(f.locked.is_empty());
        assert!(f.folded_keys.is_empty());
        assert!(f.shut.is_empty());
    }

    #[test]
    fn fold_rejects_bad_tree() {
        assert!(ws_layout_fold("{}".into(), 100.0, 100.0, 36.0, 34.0).is_none());
    }
}
