use super::appdata_db::DbState;
use super::appdata_prefs::PrefsState;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{Dismiss, InputEvent, TextArea, TextAreaEvent, TextInput};
use crate::vm::channels::{self, Reply, bool_of, num_of, str_of};
use crate::vm::devices_data::{DataFile, data_error_key, parse_files};
use crate::vm::disk_fmt::format_size;
use gpui::{App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, SharedString, Subscription, UniformListScrollHandle};
use serde_json::{Value, json};

pub fn valid_pkg(p: &str) -> bool {
    let p = p.trim();
    p.contains('.') && p.len() <= 255 && p.split('.').all(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !s.starts_with(|c: char| c.is_ascii_digit()))
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Stage<T> {
    #[default]
    Idle,
    Loading,
    Ready(T),
    Failed(SharedString),
}

impl<T> Stage<T> {
    pub fn ready(&self) -> Option<&T> {
        match self {
            Stage::Ready(v) => Some(v),
            _ => None,
        }
    }

    pub fn ready_mut(&mut self) -> Option<&mut T> {
        match self {
            Stage::Ready(v) => Some(v),
            _ => None,
        }
    }

    pub fn failed(&self) -> Option<&SharedString> {
        match self {
            Stage::Failed(e) => Some(e),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Listing {
    pub files: Vec<DataFile>,
    pub skipped: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Detail {
    Db(Box<DbState>),
    Prefs(PrefsState),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub text: SharedString,
    pub error: bool,
}

pub fn failure(reply: &Reply, cx: &App) -> Option<SharedString> {
    match reply {
        Ok(v) if bool_of(v, "ok") => None,
        Ok(v) => {
            let code = str_of(v, "error").unwrap_or("other").to_owned();
            let (key, with_detail) = data_error_key(&code);
            let base = t_args(cx, key, &[("code", code)]);
            Some(match str_of(v, "detail").filter(|_| with_detail) {
                Some(d) => SharedString::from(format!("{base} {d}")),
                None => base,
            })
        }
        Err(e) => Some(t_args(cx, e.key(), &[("detail", e.detail())])),
    }
}

pub fn cancelled(reply: &Reply) -> bool {
    matches!(reply, Ok(v) if !bool_of(v, "ok") && str_of(v, "error") == Some("cancelled"))
}

pub struct AppDataView {
    pub serial: String,
    pub name: String,
    pub(super) pkg: Option<String>,
    pub(super) listing: Stage<Listing>,
    pub(super) open: Option<String>,
    pub(super) detail: Stage<Detail>,
    pub(super) note: Option<Note>,
    pub(super) working: bool,
    pub(super) list_gen: u64,
    pub(super) detail_gen: u64,
    pub(super) pkg_input: Entity<TextInput>,
    pub(super) sql_input: Entity<TextInput>,
    pub(super) value_input: Entity<TextInput>,
    pub(super) set_input: Entity<TextArea>,
    pub(super) list_scroll: UniformListScrollHandle,
    pub(super) focus: FocusHandle,
    _subs: Vec<Subscription>,
}

impl EventEmitter<Dismiss> for AppDataView {}

impl Focusable for AppDataView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.pkg_input.focus_handle(cx)
    }
}

impl AppDataView {
    pub fn new(serial: String, name: String, cx: &mut Context<Self>) -> AppDataView {
        let pkg_input = cx.new(|cx| TextInput::new(t(cx, "devices.appdata.field"), None, cx));
        let sql_input = cx.new(|cx| TextInput::new(t(cx, "devices.data.sqlPlaceholder"), None, cx));
        let value_input = cx.new(|cx| TextInput::new(t(cx, "devices.data.value"), None, cx));
        let set_input = cx.new(|cx| TextArea::new("appdata-set", t(cx, "devices.data.setHint"), cx));
        let subs = vec![
            cx.subscribe(&pkg_input, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&sql_input, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&value_input, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&set_input, |_, _, _: &TextAreaEvent, cx| cx.notify()),
            cx.on_release(|this, cx| {
                if let Some(h) = this.db_handle() {
                    close_db(h, cx);
                }
            }),
        ];
        AppDataView {
            serial,
            name,
            pkg: None,
            listing: Stage::Idle,
            open: None,
            detail: Stage::Idle,
            note: None,
            working: false,
            list_gen: 0,
            detail_gen: 0,
            pkg_input,
            sql_input,
            value_input,
            set_input,
            list_scroll: UniformListScrollHandle::new(),
            focus: cx.focus_handle(),
            _subs: subs,
        }
    }

    pub fn listing(&self) -> &Stage<Listing> {
        &self.listing
    }

    pub fn detail(&self) -> &Stage<Detail> {
        &self.detail
    }

    pub fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }

    pub fn open_name(&self) -> Option<&str> {
        self.open.as_deref()
    }

    pub fn working(&self) -> bool {
        self.working
    }

    pub fn set_pkg(&mut self, text: &str, cx: &mut Context<Self>) {
        self.pkg_input.update(cx, |i, cx| i.set_text(text, cx));
    }

    pub(super) fn typed_pkg(&self, cx: &App) -> String {
        self.pkg_input.read(cx).text().trim().to_owned()
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        let pkg = self.typed_pkg(cx);
        if !valid_pkg(&pkg) || self.working {
            return;
        }
        self.note = None;
        self.close_detail(cx);
        self.pkg = None;
        self.listing = Stage::Loading;
        self.list_gen += 1;
        let turn = self.list_gen;
        channels::request(cx, "ccm:appdata-list", vec![json!(self.serial), json!(pkg)], move |this, r, cx| {
            if this.list_gen != turn {
                return;
            }
            match failure(&r, cx) {
                Some(e) => this.listing = Stage::Failed(e),
                None => {
                    let v = r.unwrap_or_default();
                    this.pkg = Some(pkg.clone());
                    this.listing = Stage::Ready(Listing { files: parse_files(&v), skipped: num_of(&v, "skipped").unwrap_or(0.0) as u32 });
                }
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn open_file(&mut self, name: &str, cx: &mut Context<Self>) {
        let prefs = self.listing.ready().and_then(|l| l.files.iter().find(|f| f.name == name)).map(|f| f.prefs);
        match prefs {
            Some(true) => self.open_prefs(name, cx),
            Some(false) => self.open_db(name, cx),
            None => {}
        }
    }

    pub fn reopen(&mut self, cx: &mut Context<Self>) {
        if let Some(name) = self.open.clone() {
            self.open_file(&name, cx);
        }
    }

    pub fn close_detail(&mut self, cx: &mut Context<Self>) {
        self.detail_gen += 1;
        if let Some(h) = self.db_handle() {
            close_db(h, cx);
        }
        self.detail = Stage::Idle;
        self.open = None;
        cx.notify();
    }

    pub(super) fn begin_detail(&mut self, name: &str, cx: &mut Context<Self>) -> u64 {
        self.close_detail(cx);
        self.note = None;
        self.open = Some(name.to_owned());
        self.detail = Stage::Loading;
        self.detail_gen
    }

    pub(super) fn set_note(&mut self, text: SharedString, error: bool) {
        self.note = Some(Note { text, error });
    }

    fn write(&mut self, channel: &'static str, args: Vec<Value>, done: impl FnOnce(&mut AppDataView, Reply, &mut Context<AppDataView>) + 'static, cx: &mut Context<Self>) {
        self.working = true;
        self.note = None;
        channels::request(cx, channel, args, move |this, r, cx| {
            this.working = false;
            done(this, r, cx);
            cx.notify();
        });
        cx.notify();
    }

    pub fn clear_data(&mut self, cx: &mut Context<Self>) {
        let Some(pkg) = self.pkg.clone().filter(|_| !self.working) else { return };
        let args = vec![json!(self.serial), json!(pkg)];
        self.write(
            "ccm:dev-clear-data",
            args,
            move |this, r, cx| {
                if cancelled(&r) {
                    return;
                }
                match failure(&r, cx) {
                    Some(e) => this.set_note(e, true),
                    None => {
                        this.set_pkg(&pkg, cx);
                        this.load(cx);
                        this.set_note(t_args(cx, "devices.data.cleared", &[("pkg", pkg)]), false);
                    }
                }
            },
            cx,
        );
    }

    pub fn export(&mut self, cx: &mut Context<Self>) {
        let Some(pkg) = self.pkg.clone().filter(|_| !self.working) else { return };
        let args = vec![json!(self.serial), json!(pkg)];
        self.write(
            "ccm:appdata-export",
            args,
            |this, r, cx| match failure(&r, cx) {
                Some(e) => this.set_note(e, true),
                None => {
                    let v = r.unwrap_or_default();
                    let text = t_args(
                        cx,
                        "devices.appdata.exported",
                        &[("files", num_of(&v, "files").unwrap_or(0.0).to_string()), ("size", format_size(num_of(&v, "bytes"))), ("dir", str_of(&v, "inDir").unwrap_or("").to_owned())],
                    );
                    this.set_note(text, false);
                }
            },
            cx,
        );
    }

    pub fn import(&mut self, cx: &mut Context<Self>) {
        let Some(pkg) = self.pkg.clone().filter(|_| !self.working) else { return };
        let args = vec![json!(self.serial), json!(pkg), json!(self.name)];
        self.write(
            "ccm:appdata-import",
            args,
            move |this, r, cx| match failure(&r, cx) {
                Some(e) => this.set_note(e, true),
                None => {
                    let v = r.unwrap_or_default();
                    this.set_pkg(&pkg, cx);
                    this.load(cx);
                    let text = t_args(cx, "devices.appdata.imported", &[("files", num_of(&v, "files").unwrap_or(0.0).to_string()), ("size", format_size(num_of(&v, "bytes")))]);
                    this.set_note(text, false);
                }
            },
            cx,
        );
    }
}

pub(super) fn close_db(handle: String, cx: &App) {
    let hub = channels::hub(cx);
    cx.background_executor()
        .spawn(async move {
            let _ = hub.call("ccm:appdata-db-close", &[json!(handle)]);
        })
        .detach();
}
