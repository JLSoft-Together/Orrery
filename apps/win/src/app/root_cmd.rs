use super::root::{Page, Root};
use crate::features::cmdhist::{CmdHistEvent, CmdHistView};
use crate::features::files::FilesView;
use crate::features::files::goto::Goto;
use crate::features::statusbar::cli::{self, CliDialog, CliEvent};
use crate::term::{Block, TerminalView};
use crate::ui::i18n::t;
use crate::vm::cmd_history::agent_inside;
use gpui::{AppContext, Context, Entity, Window};
use std::time::Duration;

const PANE_TRIES: usize = 20;
const PANE_WAIT: Duration = Duration::from_millis(100);

impl Root {
    fn say(&mut self, key: &str, cx: &mut Context<Self>) {
        let text = t(cx, key).to_string();
        self.note_toast(text, cx);
    }

    pub fn open_cmdhist(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_id() == Some(crate::features::cmdhist::ID) {
            self.close_overlay(window, cx);
            return;
        }
        self.show_page(Page::Workspace, window, cx);
        let Some(target) = self.workspace.read(cx).cmd_target(cx) else { return };
        let vm = self.vm.clone();
        let view = cx.new(|cx| CmdHistView::new(vm, target.term, target.shell, target.cwd, cx));
        let sub = cx.subscribe_in(&view, window, |this, _, _: &CmdHistEvent, _, cx| this.say("x4.hist.firstLine", cx));
        self.open_dialog(crate::features::cmdhist::ID, view, window, cx);
        self.attach_dialog_sub(sub);
    }

    pub fn start_cli_poll(&mut self, cx: &mut Context<Self>) {
        self.cli.update(cx, |f, cx| f.start(cx));
    }

    pub fn open_cli(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let feed = self.cli.clone();
        let view = cx.new(|cx| CliDialog::new(feed, cx));
        let sub = cx.subscribe_in(&view, window, |this, _, ev: &CliEvent, window, cx| match ev {
            CliEvent::Type(command) => this.type_cli_command(command.clone(), window, cx),
        });
        self.open_dialog(cli::ID, view, window, cx);
        self.attach_dialog_sub(sub);
    }

    fn insert_into(&mut self, term: &Entity<TerminalView>, command: &str, cx: &mut Context<Self>) -> Result<(), Block> {
        let pid = term.read(cx).shell_pid();
        let shell = !agent_inside(&self.vm.read(cx).state.terminals, pid);
        term.update(cx, |t, cx| t.insert_command(command, shell, cx)).map(|_| ())
    }

    pub fn type_cli_command(&mut self, command: String, window: &mut Window, cx: &mut Context<Self>) {
        self.close_overlay(window, cx);
        self.show_page(Page::Workspace, window, cx);
        let target = self.workspace.read(cx).cmd_target(cx);
        if let Some(term) = target.filter(|t| t.shell).and_then(|t| t.term) {
            if let Err(why) = self.insert_into(&term, &command, cx) {
                self.say(why.key(), cx);
            }
            return;
        }
        self.workspace.update(cx, |w, cx| w.new_shell(window, cx));
        let Some(term) = self.workspace.read(cx).active_terminal() else { return self.say("x4.cli.noShell", cx) };
        cx.spawn(async move |this, cx| {
            for _ in 0..PANE_TRIES {
                let done = this.update(cx, |root, cx| match root.insert_into(&term, &command, cx) {
                    Err(Block::Unavailable) => false,
                    Err(why) => {
                        root.say(why.key(), cx);
                        true
                    }
                    Ok(()) => true,
                });
                if !matches!(done, Ok(false)) {
                    return;
                }
                cx.background_executor().timer(PANE_WAIT).await;
            }
            let _ = this.update(cx, |root, cx| root.say("x4.cli.noShell", cx));
        })
        .detach();
    }

    fn files_here(&mut self, cx: &mut Context<Self>) -> Option<Entity<FilesView>> {
        let view = self.workspace.read(cx).active_tool().and_then(|v| v.downcast::<FilesView>().ok());
        view.filter(|v| v.read(cx).open_path().is_some())
    }

    pub(super) fn outline_here(&mut self, cx: &mut Context<Self>) {
        match self.files_here(cx).filter(|_| self.page == Page::Workspace) {
            Some(v) if v.read(cx).outline_supported() => v.update(cx, |v, cx| v.toggle_outline(cx)),
            Some(_) => self.say("x4.keys.noOutline", cx),
            None => self.say("keys.needFile", cx),
        }
    }

    pub(super) fn usages_here(&mut self, cx: &mut Context<Self>) {
        match self.files_here(cx).filter(|_| self.page == Page::Workspace) {
            Some(v) => v.update(cx, |v, cx| v.goto_at_caret(Goto::Usages, cx)),
            None => self.say("keys.needFile", cx),
        }
    }
}
