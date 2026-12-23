use super::super::view::SettingsView;
use super::rows::{named_id, seconds_label};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::vm::prefs_store;
use gpui::{Context, Div, prelude::*};

impl SettingsView {
    fn shortcuts_link(&self, cx: &mut Context<Self>) -> Div {
        let go = kit::button(named_id("shortcuts"), Some(Icon::Keyboard), t(cx, "set.field.open"), ButtonKind::Secondary, true, cx)
            .on_click(cx.listener(|this, _, _, cx| this.set_page(super::SettingsPage::Shortcuts, cx)));
        self.labeled("shortcuts", go, cx)
    }

    pub(in crate::features::settings) fn workspace_rows(&self, tab: &str, cx: &mut Context<Self>) -> Vec<Div> {
        if !self.env.terminals {
            return Vec::new();
        }
        match tab {
            "agent" => ["clickMenu", "menuToast", "secretGuard", "compactAuto", "agentShim"].into_iter().map(|id| self.flag_row(id, true, cx)).collect(),
            "editor" => self.editor_rows(cx),
            _ => {
                let mut rows = vec![self.count_row("maxPanes", &|n, _| n.to_string().into(), cx)];
                rows.extend(["dim", "foldMerged", "devPreviewAutoOpen", "freqCommands", "dust"].into_iter().map(|id| self.flag_row(id, true, cx)));
                rows.push(self.choice_row("fileIcons", &|v, cx| t(cx, if v == "atom" { "settings.fileIconsAtom" } else { "settings.fileIconsSimple" }), cx));
                rows
            }
        }
    }

    fn editor_rows(&self, cx: &mut Context<Self>) -> Vec<Div> {
        let p = prefs_store::get(cx).clone();
        let mut rows = vec![self.choice_row("autoSave", &|v, cx| t(cx, &format!("settings.autoSaveMode.{v}")), cx)];
        if p.choice("autoSave") == "afterDelay" {
            rows.push(self.count_row("autoSaveDelay", &seconds_label, cx));
        }
        rows.push(self.flag_row("minimap", true, cx));
        rows.push(self.flag_row("shell", true, cx));
        rows.push(self.flag_row("shellDone", p.flag("shell"), cx));
        if p.flag("shell") && p.flag("shellDone") {
            rows.push(self.count_row("shellDoneSeconds", &seconds_label, cx));
        }
        rows.push(self.shortcuts_link(cx));
        rows
    }
}
