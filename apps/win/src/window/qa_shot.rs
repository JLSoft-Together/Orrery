use gpui::{AnyWindowHandle, App, AsyncApp};
use std::time::Duration;

pub fn schedule(handle: AnyWindowHandle, cx: &mut App) {
    let Some(path) = std::env::var_os("ORRERY_WIN_SHOT") else { return };
    let delay = std::env::var("ORRERY_WIN_SHOT_DELAY_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(1500u64);
    cx.spawn(async move |cx: &mut AsyncApp| {
        cx.background_executor().timer(Duration::from_millis(delay)).await;
        let _ = handle.update(cx, |_, window, _| window.refresh());
        cx.background_executor().timer(Duration::from_millis(300)).await;
        let result = handle.update(cx, |_, window, _| window.render_to_image());
        match result {
            Ok(Ok(img)) => match img.save(&path) {
                Ok(()) => eprintln!("orrery-win: shot saved {}", path.to_string_lossy()),
                Err(e) => eprintln!("orrery-win: shot save failed: {e}"),
            },
            Ok(Err(e)) => eprintln!("orrery-win: shot failed: {e}"),
            Err(e) => eprintln!("orrery-win: shot window gone: {e}"),
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
}
