use super::super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::Space;
use crate::vm::pref_defs::{self, Kind};
use crate::vm::prefs_store;
use gpui::{App, Context, Div, SharedString, div, prelude::*};
use std::collections::HashMap;
use std::sync::OnceLock;

const EXTRA: &[(&str, &str, &str)] = &[
    ("maxPanes", "set.workspace.maxPanes", "set.workspace.maxPanesHint"),
    ("autoSaveDelay", "settings.autoSaveDelay", ""),
    ("shellDoneSeconds", "shellDone.seconds", ""),
    ("foldMerged", "railV92.foldSetting", "railV92.foldSettingHint"),
    ("devPreviewAutoOpen", "workspace.devServer.autoOpen", "workspace.devServer.autoOpenHint"),
    ("freqCommands", "freqCmd.setting", "freqCmd.settingHint"),
    ("costWarn", "sessionChipV121.settingCostWarn", "sessionChipV121.settingCostWarnHint"),
    ("quietFrom", "settings.quietFrom", ""),
    ("quietTo", "settings.quietTo", ""),
];

type Texts = HashMap<String, (String, Option<String>)>;

fn texts() -> &'static Texts {
    static TEXTS: OnceLock<Texts> = OnceLock::new();
    TEXTS.get_or_init(|| {
        let mut m: Texts = core_vm::settings::entries(false).into_iter().map(|e| (e.id, (e.label_key, e.hint_key))).collect();
        for (id, label, hint) in EXTRA {
            m.insert((*id).to_owned(), ((*label).to_owned(), (!hint.is_empty()).then(|| (*hint).to_owned())));
        }
        m
    })
}

pub fn text_of(id: &str) -> (String, Option<String>) {
    texts().get(id).cloned().unwrap_or_default()
}

pub fn field_id(id: &str) -> SharedString {
    SharedString::from(format!("settings.field.{}", pref_defs::key_of(id)))
}

pub fn named_id(name: &str) -> SharedString {
    SharedString::from(format!("settings.field.{name}"))
}

pub fn part_id(id: &str, part: &str) -> SharedString {
    SharedString::from(format!("settings.field.{}.{part}", pref_defs::key_of(id)))
}

pub fn minutes_label(n: u64, cx: &App) -> SharedString {
    if n == 0 {
        t(cx, "settings.off")
    } else if !n.is_multiple_of(60) {
        t_args(cx, "settings.minutes", &[("n", n.to_string())])
    } else {
        t_args(cx, "resources.hours", &[("n", (n / 60).to_string())])
    }
}

pub fn seconds_label(ms: u64, cx: &App) -> SharedString {
    let n = if ms.is_multiple_of(1000) { (ms / 1000).to_string() } else { format!("{:.1}", ms as f64 / 1000.0) };
    t_args(cx, "settings.seconds", &[("n", n)])
}

pub fn dollars_label(n: u64, cx: &App) -> SharedString {
    if n == 0 { t(cx, "settings.off") } else { SharedString::from(format!("${n}")) }
}

impl SettingsView {
    pub(in crate::features::settings) fn labeled(&self, id: &'static str, control: impl IntoElement, cx: &App) -> Div {
        self.labeled_hint(id, control, None, cx)
    }

    pub(in crate::features::settings) fn labeled_hint(&self, id: &'static str, control: impl IntoElement, hint: Option<SharedString>, cx: &App) -> Div {
        let (label, key) = text_of(id);
        let hint = hint.or_else(|| key.map(|h| t(cx, &h)));
        self.flash_row(id, kit::setting_row(t(cx, &label), hint, control, cx), cx)
    }

    pub(in crate::features::settings) fn flag_switch(&self, id: &'static str, enabled: bool, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let on = prefs_store::get(cx).flag(id);
        kit::switch(field_id(id), on, enabled, cx).on_click(move |_, _, cx: &mut App| {
            if enabled {
                prefs_store::update(cx, |p| p.set_flag(id, !on));
                cx.refresh_windows();
            }
        })
    }

    pub(in crate::features::settings) fn flag_row(&self, id: &'static str, enabled: bool, cx: &mut Context<Self>) -> Div {
        let sw = self.flag_switch(id, enabled, cx);
        self.labeled(id, sw, cx)
    }

    pub(in crate::features::settings) fn choice_row(&self, id: &'static str, label_of: &dyn Fn(&'static str, &App) -> SharedString, cx: &mut Context<Self>) -> Div {
        let Some(Kind::Choice(list, _)) = pref_defs::def(id).map(|d| d.kind) else { return div() };
        let cur = prefs_store::get(cx).choice(id);
        let mut seg = kit::segmented(cx);
        for v in list.iter().copied() {
            seg = seg.child(kit::segment(part_id(id, v), label_of(v, cx), v == cur, cx).on_click(cx.listener(move |_, _, _, cx| {
                prefs_store::update(cx, |p| p.set_choice(id, v));
                cx.refresh_windows();
            })));
        }
        self.labeled(id, seg, cx)
    }

    pub(in crate::features::settings) fn count_row(&self, id: &'static str, label_of: &dyn Fn(u64, &App) -> SharedString, cx: &mut Context<Self>) -> Div {
        let Some(Kind::Count(list, _)) = pref_defs::def(id).map(|d| d.kind) else { return div() };
        let cur = prefs_store::get(cx).count(id);
        let mut seg = kit::segmented(cx);
        for v in list.iter().copied() {
            seg = seg.child(kit::segment(part_id(id, &v.to_string()), label_of(v, cx), v == cur, cx).on_click(cx.listener(move |_, _, _, cx| {
                prefs_store::update(cx, |p| p.set_count(id, v));
                cx.refresh_windows();
            })));
        }
        self.labeled(id, seg, cx)
    }

    pub(in crate::features::settings) fn time_row(&self, id: &'static str, enabled: bool, cx: &mut Context<Self>) -> Div {
        let cur = prefs_store::get(cx).time(id);
        let step = move |delta: i32| {
            move |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut App| {
                if enabled {
                    prefs_store::update(cx, |p| {
                        let next = pref_defs::shift_time(&p.time(id), delta);
                        p.set_time(id, &next);
                    });
                    cx.refresh_windows();
                }
            }
        };
        let ctl = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .when(!enabled, |d| d.opacity(0.45))
            .child(kit::icon_button(part_id(id, "down"), Icon::Minus, cx).on_click(step(-30)))
            .child(kit::mono(SharedString::from(cur), Tone::Primary, cx).px(Space::SM))
            .child(kit::icon_button(part_id(id, "up"), Icon::Plus, cx).on_click(step(30)));
        self.labeled(id, ctl, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_def_has_a_label_key() {
        for d in pref_defs::DEFS {
            let covered = text_of(d.id).0;
            let kind_row = d.id.starts_with("notify") && d.id != "notifyEnable" || d.id.starts_with("toast") && d.id != "toast";
            assert!(!covered.is_empty() || kind_row, "{}", d.id);
        }
    }

    #[test]
    fn every_def_is_rendered_by_a_page() {
        let sources = ["pages/general", "pages/workspace", "pages/notify", "pages/reminders", "pages/about", "page_general"]
            .iter()
            .map(|f| std::fs::read_to_string(format!("{}/src/features/settings/{f}.rs", env!("CARGO_MANIFEST_DIR"))).expect("read page source"))
            .collect::<Vec<_>>()
            .join("\n");
        const NO_PLAYBACK_ON_WIN: [&str; 1] = ["sound"];
        for d in pref_defs::DEFS.iter().filter(|d| !NO_PLAYBACK_ON_WIN.contains(&d.id)) {
            assert!(sources.contains(&format!("\"{}\"", d.id)), "no page renders {}", d.id);
        }
    }

    #[test]
    fn field_ids_use_the_pref_key() {
        assert!(field_id("minimap").contains("field") && field_id("minimap").ends_with("ccm.minimap"));
        assert!(part_id("autoSave", "afterDelay").ends_with("ccm.autoSave.afterDelay"));
    }
}
