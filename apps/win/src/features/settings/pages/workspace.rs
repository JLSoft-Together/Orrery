use super::super::view::SettingsView;
use super::rows::{named_id, seconds_label};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::vm::prefs_store;
use gpui::{Context, Div, SharedString, prelude::*};

impl SettingsView {
    fn shortcuts_link(&self, cx: &mut Context<Self>) -> Div {
        let go = kit::button(named_id("shortcuts"), Some(Icon::Keyboard), t(cx, "set.field.open"), ButtonKind::Secondary, true, cx)
            .on_click(cx.listener(|this, _, _, cx| this.set_page(super::SettingsPage::Shortcuts, cx)));
        self.labeled("shortcuts", go, cx)
    }

    pub(in crate::features::settings) fn workspace_groups(&self, cx: &mut Context<Self>) -> Vec<(SharedString, Vec<Div>)> {
        if !self.env.terminals {
            return Vec::new();
        }
        let p = prefs_store::get(cx).clone();
        let menu = vec![self.flag_row("clickMenu", true, cx), self.flag_row("menuToast", true, cx)];
        let panes = vec![
            self.flag_row("dim", true, cx),
            self.flag_row("compactAuto", true, cx),
            self.flag_row("agentShim", true, cx),
            self.flag_row("foldMerged", true, cx),
            self.flag_row("devPreviewAutoOpen", true, cx),
            self.flag_row("freqCommands", true, cx),
            self.flag_row("dust", true, cx),
            self.flag_row("secretGuard", true, cx),
            self.choice_row("fileIcons", &|v, cx| t(cx, if v == "atom" { "settings.fileIconsAtom" } else { "settings.fileIconsSimple" }), cx),
        ];
        let mut editor = vec![self.choice_row("autoSave", &|v, cx| t(cx, &format!("settings.autoSaveMode.{v}")), cx)];
        if p.choice("autoSave") == "afterDelay" {
            editor.push(self.count_row("autoSaveDelay", &seconds_label, cx));
        }
        editor.push(self.flag_row("minimap", true, cx));
        editor.push(self.flag_row("shell", true, cx));
        editor.push(self.flag_row("shellDone", p.flag("shell"), cx));
        if p.flag("shell") && p.flag("shellDone") {
            editor.push(self.count_row("shellDoneSeconds", &seconds_label, cx));
        }
        editor.push(self.shortcuts_link(cx));
        vec![(t(cx, "mist.settings.clickMenuGroup"), menu), (t(cx, "mist.settings.panesGroup"), panes), (t(cx, "set.workspace.editor"), editor)]
    }
}
