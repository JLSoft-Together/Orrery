use super::{capture, input, metrics, query, registry, slices, wait};
use crate::app::root::Root;
use e2e_proto::{Bounds, Cmd, ErrorBody, ErrorCode, NodeInfo};
use gpui::{AnyWindowHandle, App, AsyncApp, Window, WindowHandle, px, size};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Clone)]
pub struct Ctx {
    pub handle: AnyWindowHandle,
    pub out_dir: PathBuf,
    pub allow_agent_input: bool,
}

pub fn unsupported(what: &str) -> ErrorBody {
    ErrorBody::unsupported(format!("{what} is not available on the Windows adapter"))
}

fn gone() -> ErrorBody {
    ErrorBody::new(ErrorCode::NotFound, "main window is gone")
}

fn snapshot(cx: &mut App) -> (Vec<NodeInfo>, Bounds) {
    registry::with(cx, |r| (r.infos(), r.window_bounds()))
}

fn locate(cx: &mut App, id: &str) -> Result<NodeInfo, ErrorBody> {
    let (infos, _) = snapshot(cx);
    let hits = query::flat_matches(&infos, &query::Filter { id: Some(id), role: None, text: None, within: None, all: false })?;
    query::pick_one(hits, id)
}

fn with_window<R>(ctx: &Ctx, cx: &mut App, f: impl FnOnce(&mut Window, &mut App) -> R) -> Result<R, ErrorBody> {
    ctx.handle.update(cx, |_, window, cx| f(window, cx)).map_err(|_| gone())
}

pub fn root_handle(ctx: &Ctx) -> Result<WindowHandle<Root>, ErrorBody> {
    ctx.handle.downcast::<Root>().ok_or_else(|| ErrorBody::new(ErrorCode::NotFound, "window is not the Orrery root"))
}

fn actionable(n: &NodeInfo) -> Result<(), ErrorBody> {
    if !n.enabled {
        return Err(ErrorBody::new(ErrorCode::Disabled, format!("{} is disabled", n.id)));
    }
    if !n.visible {
        return Err(ErrorBody::new(ErrorCode::Offscreen, format!("{} is outside the window", n.id)));
    }
    Ok(())
}

fn guard_agent(ctx: &Ctx, id: Option<&str>, cx: &mut App) -> Result<(), ErrorBody> {
    if ctx.allow_agent_input || id.is_some() {
        return Ok(());
    }
    let Ok(handle) = root_handle(ctx) else { return Ok(()) };
    let root = handle.entity(cx).map_err(|_| gone())?;
    let agent = root.read(cx).workspace().read(cx).active_session().is_some();
    if agent { Err(ErrorBody::forbidden("input into agent pane is not allowed")) } else { Ok(()) }
}

fn focus_by_click(ctx: &Ctx, id: &str, cx: &mut App) -> Result<(), ErrorBody> {
    let n = locate(cx, id)?;
    actionable(&n)?;
    let at = query::center(&n.bounds);
    with_window(ctx, cx, |w, cx| input::click(w, cx, at, gpui::MouseButton::Left, 1, Default::default()))
}

fn click(ctx: &Ctx, id: Option<String>, node: Option<String>, button: Option<String>, count: Option<u32>, mods: Vec<String>, cx: &mut App) -> Result<Value, ErrorBody> {
    let target = id.or(node).ok_or_else(|| ErrorBody::bad_args("click needs id"))?;
    let n = locate(cx, &target)?;
    actionable(&n)?;
    let (btn, m) = (input::button_of(button.as_deref())?, input::mods_of(&mods)?);
    let at = query::center(&n.bounds);
    with_window(ctx, cx, |w, cx| input::click(w, cx, at, btn, count.unwrap_or(1), m))?;
    Ok(json!({"hit": {"x": at.0, "y": at.1}}))
}

fn scroll(ctx: &Ctx, id: &str, dx: f64, dy: f64, to: Option<&str>, cx: &mut App) -> Result<Value, ErrorBody> {
    let n = locate(cx, id)?;
    if !n.visible {
        return Err(ErrorBody::new(ErrorCode::Offscreen, format!("{id} is outside the window")));
    }
    let (dx, dy) = match to {
        None => (dx, dy),
        Some("end") => (0.0, input::EDGE_PIXELS),
        Some("start") => (0.0, -input::EDGE_PIXELS),
        Some(_) => return Err(unsupported("scroll to a row id")),
    };
    let at = query::center(&n.bounds);
    with_window(ctx, cx, |w, cx| input::scroll(w, cx, at, dx, dy))?;
    Ok(json!({"offset": {"dx": dx, "dy": dy}}))
}

fn screenshot(ctx: &Ctx, target: &str, id: Option<&str>, scale: Option<f64>, name: &str, cx: &mut App) -> Result<Value, ErrorBody> {
    let bounds = match (target, id) {
        ("window", _) => None,
        ("element", Some(id)) => Some(locate(cx, id)?.bounds),
        _ => return Err(ErrorBody::bad_args("element screenshot needs id")),
    };
    let out = ctx.out_dir.clone();
    let (path, w, h) = with_window(ctx, cx, |window, _| capture::save(window, bounds.as_ref(), scale, &out, name))??;
    Ok(json!({"path": path, "w": w, "h": h}))
}

fn window_op(ctx: &Ctx, op: &str, w: Option<u32>, h: Option<u32>, cx: &mut App) -> Result<Value, ErrorBody> {
    with_window(ctx, cx, |window, _| match op {
        "hide" => {
            crate::window::visibility::hide(window);
            Ok(())
        }
        "show" => {
            crate::window::visibility::reveal(window);
            Ok(())
        }
        "minimize" => {
            window.minimize_window();
            Ok(())
        }
        "resize" => match (w, h) {
            (Some(w), Some(h)) => {
                window.resize(size(px(w as f32), px(h as f32)));
                Ok(())
            }
            _ => Err(ErrorBody::bad_args("resize needs w and h")),
        },
        other => Err(ErrorBody::bad_args(format!("bad window op {other}"))),
    })??;
    Ok(json!({}))
}

fn app_op(op: &str, at: Option<&str>, ms: Option<u64>, cx: &mut App) -> Result<Value, ErrorBody> {
    let delay = Duration::from_millis(ms.unwrap_or(100));
    match op {
        "quit" => {
            cx.spawn(async move |cx: &mut AsyncApp| {
                cx.background_executor().timer(delay).await;
                cx.update(|cx| cx.quit());
            })
            .detach();
            Ok(json!({}))
        }
        "crash" => match at.unwrap_or("ui") {
            "ui" => {
                cx.spawn(async move |cx: &mut AsyncApp| {
                    cx.background_executor().timer(delay).await;
                    std::process::abort();
                })
                .detach();
                Ok(json!({}))
            }
            "host-thread" => {
                std::thread::spawn(move || {
                    std::thread::sleep(delay);
                    std::process::abort();
                });
                Ok(json!({}))
            }
            other => Err(unsupported(&format!("crash where={other}"))),
        },
        "restart" | "lag" | "evict" | "clock" => Err(unsupported(&format!("app {op}"))),
        other => Err(ErrorBody::bad_args(format!("bad app op {other}"))),
    }
}

pub fn run_sync(cmd: Cmd, ctx: &Ctx, cx: &mut App) -> Result<Value, ErrorBody> {
    match cmd {
        Cmd::Tree { root, depth, visible } => {
            let (infos, win) = snapshot(cx);
            let t = query::tree(infos, win, root.as_deref(), depth, visible.unwrap_or(false))?;
            serde_json::to_value(t).map_err(|e| ErrorBody::bad_args(e.to_string()))
        }
        Cmd::Find { id, role, text, within, all } => {
            let (infos, _) = snapshot(cx);
            let hits = query::flat_matches(&infos, &query::Filter { id: id.as_deref(), role: role.as_deref(), text: text.as_deref(), within: within.as_deref(), all })?;
            if all {
                return serde_json::to_value(hits).map_err(|e| ErrorBody::bad_args(e.to_string()));
            }
            let what = id.or(text).or(role).unwrap_or_else(|| "*".into());
            serde_json::to_value(query::pick_one(hits, &what)?).map_err(|e| ErrorBody::bad_args(e.to_string()))
        }
        Cmd::Text { id } => {
            let n = locate(cx, &id)?;
            Ok(Value::String(if n.value.is_empty() { n.label } else { n.value }))
        }
        Cmd::Click { id, node, button, count, mods } => click(ctx, id, node, button, count, mods, cx),
        Cmd::Type { text, id } => {
            guard_agent(ctx, id.as_deref(), cx)?;
            if let Some(id) = &id {
                focus_by_click(ctx, id, cx)?;
            }
            with_window(ctx, cx, |w, cx| input::type_text(w, cx, &text))?;
            Ok(json!({}))
        }
        Cmd::Key { combo, id, os } => {
            if os {
                return Err(unsupported("os-level key input"));
            }
            guard_agent(ctx, id.as_deref(), cx)?;
            if let Some(id) = &id {
                focus_by_click(ctx, id, cx)?;
            }
            with_window(ctx, cx, |w, cx| input::key(w, cx, &combo))??;
            Ok(json!({}))
        }
        Cmd::Scroll { id, dx, dy, to } => scroll(ctx, &id, dx, dy, to.as_deref(), cx),
        Cmd::Screenshot { target, id, scale, name } => screenshot(ctx, &target, id.as_deref(), scale, &name, cx),
        Cmd::Metrics { window } => Ok(metrics::read(window, cx)),
        Cmd::Window { op, w, h } => window_op(ctx, &op, w, h, cx),
        Cmd::App { op, at, ms } => app_op(&op, at.as_deref(), ms, cx),
        Cmd::Vm { slice } => slices::vm(root_handle(ctx)?, &slice, cx),
        Cmd::Menu { .. } => Err(ErrorBody::unsupported("Windows has no menu bar")),
        Cmd::StatusItem { op, id } => slices::status_item(&op, id.as_deref()),
        Cmd::Answer { dialog, value } => slices::answer(&dialog, value),
        Cmd::NotifyLog { since } => Ok(slices::notify_log(since)),
        Cmd::PrefsGet { key } => slices::prefs_get(&key, cx),
        Cmd::PrefsSet { key, value } => slices::prefs_set(&key, value, cx),
        other => Err(unsupported(other.name())),
    }
}

pub async fn run(cmd: Cmd, ctx: &Ctx, cx: &mut AsyncApp) -> Result<Value, ErrorBody> {
    match cmd {
        Cmd::WaitFor { cond, timeout_ms } => wait::wait_for(cond, timeout_ms, cx).await,
        other => cx.update(|app| run_sync(other, ctx, app)),
    }
}
