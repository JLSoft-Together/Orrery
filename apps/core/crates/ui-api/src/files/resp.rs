use crate::wire::PreviewOutcome;
use serde::{Deserialize, Serialize};

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesView {
    pub kind: String,
    pub path: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub size: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub mtime_ms: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub lang: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub bom: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub eol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub invalid_utf8: Option<bool>,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesLogChunk {
    pub ok: bool,
    pub path: String,
    pub text: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub start: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub end: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub size: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub mtime_ms: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub reset: Option<bool>,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesWritten {
    pub ok: bool,
    pub path: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub mtime_ms: f64,
    #[cfg_attr(test, ts(type = "number"))]
    pub size: u64,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesVersion {
    pub id: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub time: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub size: u64,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesVersions {
    pub ok: bool,
    pub versions: Vec<FilesVersion>,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesVersionText {
    pub ok: bool,
    pub text: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub time: i64,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesDirRow {
    pub name: String,
    pub path: String,
    pub directory: bool,
    pub out_of_root: bool,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesEntryDone {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub path: Option<String>,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesMatch {
    pub path: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub line: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub col: i64,
    pub text: String,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesSearchDone {
    pub ok: bool,
    pub matches: Vec<FilesMatch>,
    pub truncated: bool,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesCommand {
    pub name: String,
    pub description: String,
    pub scope: String,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesCommands {
    pub ok: bool,
    pub commands: Vec<FilesCommand>,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesNotes {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub text: Option<String>,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub mtime_ms: Option<f64>,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesDraftDone {
    pub ok: bool,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesDraftRow {
    pub path: String,
    pub root: String,
    pub owner: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub time: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub seq: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub base_mtime: f64,
    #[cfg_attr(test, ts(type = "number"))]
    pub size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub changed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub missing: Option<bool>,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesDrafts {
    pub ok: bool,
    pub drafts: Vec<FilesDraftRow>,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilesDraftText {
    pub ok: bool,
    pub text: String,
    #[cfg_attr(test, ts(type = "number"))]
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
