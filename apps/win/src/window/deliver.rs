use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, AsyncWindowContext, Subscription, Window};

pub const RETRY_MS: [u64; 4] = [8, 16, 33, 66];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowGone;

pub struct Door {
    gone: Rc<Cell<bool>>,
    _closed: Subscription,
}

impl Door {
    pub fn of(window: &Window, cx: &App) -> Door {
        let (gone, id) = (Rc::new(Cell::new(false)), window.window_handle().window_id());
        let flag = gone.clone();
        let _closed = cx.on_window_closed(move |_, closed| {
            if closed == id {
                flag.set(true);
            }
        });
        Door { gone, _closed }
    }

    pub async fn deliver(&self, cx: &mut AsyncWindowContext, work: impl FnOnce(&mut Window, &mut App)) -> Result<(), WindowGone> {
        let mut work = Some(work);
        let mut tries = 0;
        loop {
            let sent = cx.update(|window, cx| {
                if let Some(work) = work.take() {
                    work(window, cx);
                }
            });
            if sent.is_ok() || work.is_none() {
                return Ok(());
            }
            if self.gone.get() {
                return Err(WindowGone);
            }
            let wait = RETRY_MS[tries.min(RETRY_MS.len() - 1)];
            tries += 1;
            cx.background_executor().timer(Duration::from_millis(wait)).await;
        }
    }
}
