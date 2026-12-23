use super::view::WorkspaceView;
use crate::ui::tokens::shell::Panes;
use gpui::{Context, Task};

#[derive(Default)]
pub struct Hover {
    pub seam_hot: Option<usize>,
    pub tab: Option<(usize, usize)>,
    pub drop: Option<super::dock::DropSpot>,
    seam_timer: Option<Task<()>>,
}

pub fn divider_visible(active: usize, len: usize, g: usize, i: usize, hovered: Option<(usize, usize)>) -> bool {
    crate::ui::kit::divider_between(active, len, i) && !matches!(hovered, Some((hg, hi)) if hg == g && (hi == i || hi == i + 1))
}

impl WorkspaceView {
    pub(super) fn tab_hover(&mut self, g: usize, i: usize, hovered: bool, cx: &mut Context<Self>) {
        let next = if hovered {
            Some((g, i))
        } else if self.hover.tab == Some((g, i)) {
            None
        } else {
            return;
        };
        if self.hover.tab != next {
            self.hover.tab = next;
            cx.notify();
        }
    }

    pub(super) fn seam_hover(&mut self, g: usize, hovered: bool, cx: &mut Context<Self>) {
        if !hovered {
            self.hover.seam_timer = None;
            if self.hover.seam_hot == Some(g) {
                self.hover.seam_hot = None;
                cx.notify();
            }
            return;
        }
        if self.hover.seam_hot == Some(g) {
            return;
        }
        let timer = cx.background_executor().timer(Panes::SPLIT_DELAY);
        self.hover.seam_timer = Some(cx.spawn(async move |this, cx| {
            timer.await;
            let _ = this.update(cx, |this, cx| {
                this.hover.seam_hot = Some(g);
                cx.notify();
            });
        }));
    }

}

#[cfg(test)]
mod tests {
    use super::divider_visible;

    #[test]
    fn a_hovered_tab_hides_the_dividers_on_both_sides() {
        let shown: Vec<bool> = (0..5).map(|i| divider_visible(5, 6, 0, i, Some((0, 2)))).collect();
        assert_eq!(shown, vec![true, false, false, true, false]);
        let none: Vec<bool> = (0..5).map(|i| divider_visible(5, 6, 0, i, None)).collect();
        assert_eq!(none, vec![true, true, true, true, false]);
    }

    #[test]
    fn hover_in_another_group_hides_nothing() {
        assert!(divider_visible(5, 6, 0, 1, Some((1, 1))));
        assert!(divider_visible(5, 6, 0, 1, Some((1, 2))));
    }
}
