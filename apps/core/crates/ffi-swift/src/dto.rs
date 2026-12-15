use std::fmt;

use host_core::facade::{
    Attention, Capture, Confirm, DialogKind, Frame, NativeDialog, Notice, NoticeReply, Pick, SaveAs, Target, ToastAction, UserDir, WebBoot,
};

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct HostConfigDto {
    pub version: String,
    pub args: Vec<String>,
}

#[derive(Clone, PartialEq, Eq, uniffi::Record)]
pub struct WebBootDto {
    pub url: String,
    pub init_script: String,
}

impl fmt::Debug for WebBootDto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted>")
    }
}

impl From<WebBoot> for WebBootDto {
    fn from(b: WebBoot) -> Self {
        WebBootDto { url: b.url, init_script: b.init_script }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FrameDto {
    pub rev: u64,
    pub full: bool,
    pub terminals: Vec<String>,
}

impl From<Frame> for FrameDto {
    fn from(f: Frame) -> Self {
        FrameDto { rev: f.rev, full: f.full, terminals: f.terminals }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TargetDto {
    Pages,
    Main,
    Owner { label: String },
}

impl From<Target> for TargetDto {
    fn from(t: Target) -> Self {
        match t {
            Target::Pages => TargetDto::Pages,
            Target::Main => TargetDto::Main,
            Target::Owner(label) => TargetDto::Owner { label },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum DialogKindDto {
    Info,
    Warning,
    Error,
}

impl From<DialogKind> for DialogKindDto {
    fn from(k: DialogKind) -> Self {
        match k {
            DialogKind::Info => DialogKindDto::Info,
            DialogKind::Warning => DialogKindDto::Warning,
            DialogKind::Error => DialogKindDto::Error,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ConfirmDto {
    pub title: String,
    pub detail: String,
    pub buttons: Vec<String>,
    pub cancel: u32,
    pub kind: DialogKindDto,
}

impl From<&Confirm> for ConfirmDto {
    fn from(c: &Confirm) -> Self {
        ConfirmDto { title: c.title.clone(), detail: c.detail.clone(), buttons: c.buttons.clone(), cancel: c.cancel as u32, kind: c.kind.into() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FileFilterDto {
    pub name: String,
    pub extensions: Vec<String>,
}

fn filters(list: &[(String, Vec<String>)]) -> Vec<FileFilterDto> {
    list.iter().map(|(name, extensions)| FileFilterDto { name: name.clone(), extensions: extensions.clone() }).collect()
}

fn path_text(p: &Option<std::path::PathBuf>) -> Option<String> {
    p.as_ref().map(|p| p.to_string_lossy().into_owned())
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PickDto {
    pub title: Option<String>,
    pub folder: bool,
    pub multiple: bool,
    pub start: Option<String>,
    pub filters: Vec<FileFilterDto>,
    pub create_dirs: bool,
}

impl From<&Pick> for PickDto {
    fn from(p: &Pick) -> Self {
        PickDto { title: p.title.clone(), folder: p.folder, multiple: p.multiple, start: path_text(&p.start), filters: filters(&p.filters), create_dirs: p.create_dirs }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SaveAsDto {
    pub title: Option<String>,
    pub start: Option<String>,
    pub name: Option<String>,
    pub filters: Vec<FileFilterDto>,
}

impl From<&SaveAs> for SaveAsDto {
    fn from(s: &SaveAs) -> Self {
        SaveAsDto { title: s.title.clone(), start: path_text(&s.start), name: s.name.clone(), filters: filters(&s.filters) }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ToastActionDto {
    pub id: String,
    pub label: String,
}

impl From<&ToastAction> for ToastActionDto {
    fn from(a: &ToastAction) -> Self {
        ToastActionDto { id: a.id.clone(), label: a.label.clone() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct NoticeReplyDto {
    pub pane_key: String,
    pub item_id: String,
    pub stamp: String,
    pub placeholder: String,
    pub send_label: String,
}

impl From<&NoticeReply> for NoticeReplyDto {
    fn from(r: &NoticeReply) -> Self {
        NoticeReplyDto { pane_key: r.pane_key.clone(), item_id: r.item_id.clone(), stamp: r.stamp.clone(), placeholder: r.placeholder.clone(), send_label: r.send_label.clone() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct NoticeDto {
    pub tag: Option<String>,
    pub title: String,
    pub body: String,
    pub actions: Vec<ToastActionDto>,
    pub reply: Option<NoticeReplyDto>,
    pub link: Option<String>,
    pub silent: bool,
    pub persistent: bool,
    pub dismiss: Option<String>,
}

impl From<&Notice> for NoticeDto {
    fn from(n: &Notice) -> Self {
        NoticeDto {
            tag: n.tag.clone(),
            title: n.title.clone(),
            body: n.body.clone(),
            actions: n.actions.iter().map(Into::into).collect(),
            reply: n.reply.as_ref().map(Into::into),
            link: n.link.clone(),
            silent: n.silent,
            persistent: n.persistent,
            dismiss: n.dismiss.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum AttentionDto {
    Informational,
    Critical,
    Stop,
}

impl From<Attention> for AttentionDto {
    fn from(a: Attention) -> Self {
        match a {
            Attention::Informational => AttentionDto::Informational,
            Attention::Critical => AttentionDto::Critical,
            Attention::Stop => AttentionDto::Stop,
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum CaptureDto {
    MainWindow,
    Rect { owner: String, x: f64, y: f64, w: f64, h: f64 },
    Guest { owner: String, id: String },
}

impl From<&Capture> for CaptureDto {
    fn from(c: &Capture) -> Self {
        match c {
            Capture::MainWindow => CaptureDto::MainWindow,
            Capture::Rect { owner, x, y, w, h } => CaptureDto::Rect { owner: owner.clone(), x: *x, y: *y, w: *w, h: *h },
            Capture::Guest { owner, id } => CaptureDto::Guest { owner: owner.clone(), id: id.clone() },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum UserDirDto {
    Home,
    Download,
    Document,
    Picture,
    Video,
    Desktop,
    Audio,
    AppData,
    AppLocalData,
    Config,
}

impl From<UserDir> for UserDirDto {
    fn from(d: UserDir) -> Self {
        match d {
            UserDir::Home => UserDirDto::Home,
            UserDir::Download => UserDirDto::Download,
            UserDir::Document => UserDirDto::Document,
            UserDir::Picture => UserDirDto::Picture,
            UserDir::Video => UserDirDto::Video,
            UserDir::Desktop => UserDirDto::Desktop,
            UserDir::Audio => UserDirDto::Audio,
            UserDir::AppData => UserDirDto::AppData,
            UserDir::AppLocalData => UserDirDto::AppLocalData,
            UserDir::Config => UserDirDto::Config,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NativeDialogDto {
    Settings { page: Option<String> },
    Confirm { req: ConfirmDto },
    About,
}

impl From<NativeDialog> for NativeDialogDto {
    fn from(d: NativeDialog) -> Self {
        match d {
            NativeDialog::Settings { page } => NativeDialogDto::Settings { page },
            NativeDialog::Confirm(c) => NativeDialogDto::Confirm { req: (&c).into() },
            NativeDialog::About => NativeDialogDto::About,
        }
    }
}
