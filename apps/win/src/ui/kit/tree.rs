use super::e2e::e2e_part;
use super::list::{ListKey, ListModel, Pick, RowFn, VirtualList};
use super::list_row::{fold_slot, indent};
use super::text::{Tone, icon, truncate};
use crate::ui::icons::Icon;
use gpui::{AnyElement, App, FocusHandle, Pixels, SharedString, UniformListScrollHandle, Window, div, prelude::*};
use std::collections::HashSet;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub key: SharedString,
    pub label: SharedString,
    pub depth: u8,
    pub branch: bool,
}

impl TreeNode {
    pub fn leaf(key: &str, label: &str, depth: u8) -> TreeNode {
        TreeNode { key: key.to_owned().into(), label: label.to_owned().into(), depth, branch: false }
    }

    pub fn branch(key: &str, label: &str, depth: u8) -> TreeNode {
        TreeNode { branch: true, ..TreeNode::leaf(key, label, depth) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeOutcome {
    None,
    Moved,
    Toggled(usize),
    Activate(usize),
}

#[derive(Clone, Debug)]
pub struct TreeModel {
    nodes: Vec<TreeNode>,
    expanded: HashSet<SharedString>,
    visible: Vec<usize>,
    pub list: ListModel,
}

impl TreeModel {
    pub fn new(nodes: Vec<TreeNode>, row_h: f32, viewport_h: f32) -> TreeModel {
        let mut m = TreeModel { nodes, expanded: HashSet::new(), visible: Vec::new(), list: ListModel::new(0, row_h, viewport_h) };
        m.rebuild();
        m
    }

    fn rebuild(&mut self) {
        let keep = self.list.active.map(|i| self.visible[i]);
        self.visible.clear();
        let mut skip_below: Option<u8> = None;
        for (i, n) in self.nodes.iter().enumerate() {
            if let Some(d) = skip_below {
                if n.depth > d {
                    continue;
                }
                skip_below = None;
            }
            self.visible.push(i);
            if n.branch && !self.expanded.contains(&n.key) {
                skip_below = Some(n.depth);
            }
        }
        self.list.set_count(self.visible.len());
        if let Some(at) = keep.and_then(|node| self.visible.binary_search(&node).ok()) {
            self.list.active = Some(at);
        }
    }

    pub fn len(&self) -> usize {
        self.visible.len()
    }

    pub fn is_empty(&self) -> bool {
        self.visible.is_empty()
    }

    pub fn node(&self, vis: usize) -> Option<&TreeNode> {
        self.visible.get(vis).map(|i| &self.nodes[*i])
    }

    pub fn is_expanded(&self, vis: usize) -> bool {
        self.node(vis).is_some_and(|n| self.expanded.contains(&n.key))
    }

    pub fn expand(&mut self, vis: usize) -> bool {
        match self.node(vis) {
            Some(n) if n.branch && !self.expanded.contains(&n.key) => {
                let k = n.key.clone();
                self.expanded.insert(k);
                self.rebuild();
                true
            }
            _ => false,
        }
    }

    pub fn collapse(&mut self, vis: usize) -> bool {
        match self.node(vis) {
            Some(n) if n.branch && self.expanded.contains(&n.key) => {
                let k = n.key.clone();
                self.expanded.remove(&k);
                self.rebuild();
                true
            }
            _ => false,
        }
    }

    pub fn toggle(&mut self, vis: usize) -> bool {
        self.expand(vis) || self.collapse(vis)
    }

    pub fn reveal_key(&mut self, key: &str) -> bool {
        let Some(at) = self.nodes.iter().position(|n| n.key == key) else { return false };
        let mut depth = self.nodes[at].depth;
        for i in (0..at).rev() {
            if depth == 0 {
                break;
            }
            if self.nodes[i].depth < depth {
                depth = self.nodes[i].depth;
                let k = self.nodes[i].key.clone();
                self.expanded.insert(k);
            }
        }
        self.rebuild();
        match self.visible.binary_search(&at) {
            Ok(v) => {
                self.list.click(v, Pick::default());
                true
            }
            Err(_) => false,
        }
    }

    fn parent_of(&self, vis: usize) -> Option<usize> {
        let depth = self.node(vis)?.depth;
        if depth == 0 {
            return None;
        }
        (0..vis).rev().find(|i| self.node(*i).is_some_and(|n| n.depth < depth))
    }

    pub fn key(&mut self, key: &str) -> TreeOutcome {
        let Some(vis) = self.list.active else {
            return match super::list::list_key_of(key).is_some_and(|k| self.list.key(k)) {
                true => TreeOutcome::Moved,
                false => TreeOutcome::None,
            };
        };
        match key {
            "right" => {
                if self.expand(vis) {
                    TreeOutcome::Toggled(vis)
                } else if self.node(vis).is_some_and(|n| n.branch) && self.node(vis + 1).is_some_and(|c| c.depth > self.node(vis).map_or(0, |n| n.depth)) {
                    self.list.set_active(vis + 1);
                    TreeOutcome::Moved
                } else {
                    TreeOutcome::None
                }
            }
            "left" => {
                if self.collapse(vis) {
                    TreeOutcome::Toggled(vis)
                } else if let Some(p) = self.parent_of(vis) {
                    self.list.set_active(p);
                    TreeOutcome::Moved
                } else {
                    TreeOutcome::None
                }
            }
            "enter" | "space" => {
                if self.node(vis).is_some_and(|n| n.branch) {
                    self.toggle(vis);
                    TreeOutcome::Toggled(vis)
                } else {
                    self.list.click(vis, Pick::default());
                    TreeOutcome::Activate(vis)
                }
            }
            other => match super::list::list_key_of(other) {
                Some(k) if self.list.key(k) => TreeOutcome::Moved,
                _ => TreeOutcome::None,
            },
        }
    }

    pub fn pick(&mut self, vis: usize) -> TreeOutcome {
        if !self.list.click(vis, Pick::default()) {
            return TreeOutcome::None;
        }
        if self.node(vis).is_some_and(|n| n.branch) {
            self.toggle(vis);
            TreeOutcome::Toggled(vis)
        } else {
            TreeOutcome::Activate(vis)
        }
    }
}

type KeyCb = Rc<dyn Fn(&'static str, &mut Window, &mut App)>;
type PickCb = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Tree {
    name: SharedString,
    model: Rc<TreeModel>,
    row_h: Pixels,
    scroll: UniformListScrollHandle,
    focus: Option<FocusHandle>,
    on_key: Option<KeyCb>,
    on_pick: Option<PickCb>,
}

impl Tree {
    pub fn new(name: impl Into<SharedString>, model: Rc<TreeModel>, row_h: Pixels, scroll: UniformListScrollHandle) -> Tree {
        Tree { name: name.into(), model, row_h, scroll, focus: None, on_key: None, on_pick: None }
    }

    pub fn focus(mut self, h: FocusHandle) -> Tree {
        self.focus = Some(h);
        self
    }

    pub fn on_key(mut self, f: impl Fn(&'static str, &mut Window, &mut App) + 'static) -> Tree {
        self.on_key = Some(Rc::new(f));
        self
    }

    pub fn on_pick(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Tree {
        self.on_pick = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Tree {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let model = self.model.clone();
        let name = self.name.clone();
        let row: RowFn = Rc::new(move |ix, _, _, _, cx| -> AnyElement {
            let Some(n) = model.node(ix) else { return div().into_any_element() };
            let slot = fold_slot(e2e_part("tree", &name, &format!("{}.fold", n.key)));
            let lead = if n.branch { slot.child(icon(if model.is_expanded(ix) { Icon::ChevronDown } else { Icon::ChevronRight }, Tone::Tertiary, cx)) } else { slot };
            div().flex().items_center().gap(crate::ui::tokens::Space::SM).w_full().pl(indent(n.depth)).child(lead).child(truncate(n.label.clone())).into_any_element()
        });
        let mut list = VirtualList::new(format!("tree.{}", self.name), self.model.len(), self.row_h, self.scroll, row).state(self.model.list.active, Rc::new(self.model.list.selected.clone()));
        if let Some(f) = self.focus {
            list = list.focus(f);
        }
        let on_key = self.on_key.clone();
        if let Some(h) = self.on_key {
            list = list.on_key(move |k, window, cx| {
                let name = match k {
                    ListKey::Up => "up",
                    ListKey::Down => "down",
                    ListKey::PageUp => "pageup",
                    ListKey::PageDown => "pagedown",
                    ListKey::Home => "home",
                    ListKey::End => "end",
                };
                h(name, window, cx);
            });
        }
        if let Some(h) = self.on_pick {
            list = list.on_pick(move |ix, _, window, cx| h(ix, window, cx));
        }
        let mut root = div().size_full().min_h(gpui::px(0.0)).child(list);
        if let Some(h) = on_key {
            root = root.on_key_down(move |ev: &gpui::KeyDownEvent, window, cx| {
                let name = match ev.keystroke.key.as_str() {
                    "left" => "left",
                    "right" => "right",
                    "enter" => "enter",
                    "space" => "space",
                    _ => return,
                };
                cx.stop_propagation();
                h(name, window, cx);
            });
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn sample() -> TreeModel {
        let n = vec![
            TreeNode::branch("src", "src", 0),
            TreeNode::branch("src/ui", "ui", 1),
            TreeNode::leaf("src/ui/a.rs", "a.rs", 2),
            TreeNode::leaf("src/ui/b.rs", "b.rs", 2),
            TreeNode::leaf("src/lib.rs", "lib.rs", 1),
            TreeNode::branch("docs", "docs", 0),
            TreeNode::leaf("docs/x.md", "x.md", 1),
        ];
        TreeModel::new(n, 24.0, 240.0)
    }

    #[test]
    fn starts_collapsed_and_expands_one_level() {
        let mut t = sample();
        assert_eq!(t.len(), 2);
        assert!(t.expand(0));
        assert_eq!(t.len(), 4);
        assert!(t.expand(1));
        assert_eq!(t.len(), 6);
        assert!(t.collapse(0));
        assert_eq!(t.len(), 2);
        assert!(t.expand(0));
        assert_eq!(t.len(), 6);
    }

    #[test]
    fn arrow_keys_expand_descend_collapse_and_ascend() {
        let mut t = sample();
        t.list.set_active(0);
        assert_eq!(t.key("right"), TreeOutcome::Toggled(0));
        assert_eq!(t.key("right"), TreeOutcome::Moved);
        assert_eq!(t.list.active, Some(1));
        assert_eq!(t.key("right"), TreeOutcome::Toggled(1));
        assert_eq!(t.key("down"), TreeOutcome::Moved);
        assert_eq!(t.key("left"), TreeOutcome::Moved);
        assert_eq!(t.list.active, Some(1));
        assert_eq!(t.key("left"), TreeOutcome::Toggled(1));
        assert_eq!(t.key("left"), TreeOutcome::Moved);
        assert_eq!(t.list.active, Some(0));
        assert_eq!(t.key("left"), TreeOutcome::Toggled(0));
        assert_eq!(t.key("left"), TreeOutcome::None);
    }

    #[test]
    fn enter_toggles_branch_and_activates_leaf() {
        let mut t = sample();
        t.expand(0);
        t.list.set_active(2);
        assert_eq!(t.key("enter"), TreeOutcome::Activate(2));
        assert_eq!(t.pick(1), TreeOutcome::Toggled(1));
        assert_eq!(t.pick(99), TreeOutcome::None);
    }

    #[test]
    fn active_node_survives_collapse_of_other_branch() {
        let mut t = sample();
        t.expand(0);
        t.list.set_active(2);
        assert_eq!(t.node(2).map(|n| n.key.as_ref()), Some("src/lib.rs"));
        t.expand(1);
        assert_eq!(t.list.active, Some(4));
        assert_eq!(t.node(4).map(|n| n.key.as_ref()), Some("src/lib.rs"));
        t.expand(5);
        t.collapse(5);
        assert_eq!(t.list.active, Some(4));
    }

    #[test]
    fn reveal_key_opens_every_ancestor() {
        let mut t = sample();
        assert!(t.reveal_key("src/ui/b.rs"));
        assert_eq!(t.node(t.list.active.unwrap()).map(|n| n.key.as_ref()), Some("src/ui/b.rs"));
        assert_eq!(t.len(), 6);
        assert!(!t.reveal_key("nope"));
    }

    #[test]
    fn hundred_thousand_nodes_flatten_and_toggle_fast() {
        let mut nodes = Vec::with_capacity(100_000);
        for d in 0..100 {
            nodes.push(TreeNode::branch(&format!("d{d}"), &format!("dir {d}"), 0));
            for f in 0..999 {
                nodes.push(TreeNode::leaf(&format!("d{d}/f{f}"), &format!("file {f}"), 1));
            }
        }
        let t0 = Instant::now();
        let mut t = TreeModel::new(nodes, 24.0, 720.0);
        let build = t0.elapsed();
        assert_eq!(t.len(), 100);
        let t1 = Instant::now();
        for d in (0..100).rev() {
            t.expand(d);
        }
        let expand_all = t1.elapsed();
        assert_eq!(t.len(), 99_900 + 100);
        let t2 = Instant::now();
        for i in 0..500 {
            t.list.scroll_by(((i * 977) % 5000) as f32);
            let r = t.list.visible_range(3);
            assert!(r.len() < 50);
        }
        println!("tree 100k nodes: build {build:?}, expand 100 branches one by one {expand_all:?}, 500 scroll+range {:?}", t2.elapsed());
        assert!(build.as_millis() < 200);
    }
}
