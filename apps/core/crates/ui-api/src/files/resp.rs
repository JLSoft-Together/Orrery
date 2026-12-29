use crate::wire::PreviewOutcome;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesView {
    pub kind: String,
    pub path: String,
    pub size: u64,
    pub mtime_ms: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bom: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invalid_utf8: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesLogChunk {
    pub ok: bool,
    pub path: String,
    pub text: String,
    pub start: u64,
    pub end: u64,
    pub size: u64,
    pub mtime_ms: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesWritten {
    pub ok: bool,
    pub path: String,
    pub mtime_ms: f64,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesVersion {
    pub id: String,
    pub time: i64,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesVersions {
    pub ok: bool,
    pub versions: Vec<FilesVersion>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesVersionText {
    pub ok: bool,
    pub text: String,
    pub time: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesDirRow {
    pub name: String,
    pub path: String,
    pub directory: bool,
    pub out_of_root: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesEntryDone {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesMatch {
    pub path: String,
    pub line: i64,
    pub col: i64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesSearchDone {
    pub ok: bool,
    pub matches: Vec<FilesMatch>,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesCommand {
    pub name: String,
    pub description: String,
    pub scope: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesCommands {
    pub ok: bool,
    pub commands: Vec<FilesCommand>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesNotes {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    pub mtime_ms: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesDraftDone {
    pub ok: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesDraftRow {
    pub path: String,
    pub root: String,
    pub owner: String,
    pub time: i64,
    pub seq: u64,
    pub base_mtime: f64,
    pub size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesDrafts {
    pub ok: bool,
    pub drafts: Vec<FilesDraftRow>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesDraftText {
    pub ok: bool,
    pub text: String,
    pub time: i64,
}

pub type LogReadResp = PreviewOutcome<FilesLogChunk>;
pub type FileWriteResp = PreviewOutcome<FilesWritten>;
pub type VersionsResp = PreviewOutcome<FilesVersions>;
pub type VersionTextResp = PreviewOutcome<FilesVersionText>;
pub type EntryResp = PreviewOutcome<FilesEntryDone>;
pub type SearchResp = PreviewOutcome<FilesSearchDone>;
pub type CommandsResp = PreviewOutcome<FilesCommands>;
pub type NotesResp = PreviewOutcome<FilesNotes>;
pub type DraftDoneResp = PreviewOutcome<FilesDraftDone>;
pub type DraftListResp = PreviewOutcome<FilesDrafts>;
pub type DraftTextResp = PreviewOutcome<FilesDraftText>;
