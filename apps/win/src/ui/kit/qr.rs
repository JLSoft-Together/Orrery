use crate::ui::theme::theme;
use crate::ui::tokens::{Radius, Size, Space};
use gpui::{App, Div, div, prelude::*};

pub fn qr(text: &str, cx: &App) -> Option<Div> {
    let (w, cells) = crate::vm::qr::matrix(text)?;
    let th = theme(cx);
    let (dark, light) = if th.is_dark() { (th.canvas, th.ink) } else { (th.ink, th.canvas) };
    let mut grid = div().flex().flex_col().p(Space::XL).bg(light).rounded(Radius::CARD).flex_none();
    for y in 0..w {
        let mut row = div().flex().flex_none();
        for x in 0..w {
            let on = cells[y * w + x];
            row = row.child(div().size(Size::QR_MODULE).flex_none().bg(if on { dark } else { light }));
        }
        grid = grid.child(row);
    }
    Some(grid)
}
