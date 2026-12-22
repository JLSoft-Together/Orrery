mod resp;

use crate::legacy::Legacy;
use crate::wire::{bind, Inner, StrArg};
use crate::obj_req;
use core_desk::preview::history::LocalHistory;
use core_desk::preview::ipc_files;
use core_desk::{Desk, DeskEnv};
use std::sync::Arc;

pub use resp::*;

pub const MODULE: &str = "previewFiles";
pub const CHANNELS: &[&str] = &[
    "ccm:read-file",
    "ccm:log-read",
    "ccm:file-write",
    "ccm:lh-list",
    "ccm:lh-read",
    "ccm:list-dir",
    "ccm:create-entry",
    "ccm:rename-entry",
    "ccm:trash-entry",
    "ccm:search",
    "ccm:commands-list",
    "ccm:notes-read",
    "ccm:notes-write",
];

obj_req!(LogReadReq { path => "path": s, from => "from": f, end => "end": f, bytes => "bytes": f });
obj_req!(FileWriteReq { path => "path": s, text => "text": s, expected_mtime => "expectedMtime": f, require_history => "requireHistory": v, auto => "auto": v });
obj_req!(LhReadReq { path => "path": s, id => "id": v });
obj_req!(ListDirReq { root => "root": s, dir => "dir": s });
obj_req!(CreateEntryReq { root => "root": s, parent => "parent": s, name => "name": v, kind => "kind": v });
obj_req!(RenameEntryReq { root => "root": s, path => "path": s, name => "name": v });
obj_req!(TrashEntryReq { root => "root": s, path => "path": s });
obj_req!(SearchReq { query => "query": v, dir => "dir": s });
obj_req!(NotesWriteReq { root => "root": s, text => "text": v });

pub fn register(desk: &mut Desk, env: &DeskEnv) {
    let history = Arc::new(LocalHistory::new(env.data_dir.clone()));
    let mut old = Desk::new();
    ipc_files::register(&mut old, env, history);
    let inner = Inner::new(old.caller());
    let mut l = Legacy::new(desk, MODULE);
    bind::<StrArg, Option<FilesView>>(&mut l, &inner, "ccm:read-file");
    bind::<LogReadReq, LogReadResp>(&mut l, &inner, "ccm:log-read");
    bind::<FileWriteReq, FileWriteResp>(&mut l, &inner, "ccm:file-write");
    bind::<StrArg, VersionsResp>(&mut l, &inner, "ccm:lh-list");
    bind::<LhReadReq, VersionTextResp>(&mut l, &inner, "ccm:lh-read");
    bind::<ListDirReq, Option<Vec<FilesDirRow>>>(&mut l, &inner, "ccm:list-dir");
    bind::<CreateEntryReq, EntryResp>(&mut l, &inner, "ccm:create-entry");
    bind::<RenameEntryReq, EntryResp>(&mut l, &inner, "ccm:rename-entry");
    bind::<TrashEntryReq, EntryResp>(&mut l, &inner, "ccm:trash-entry");
    bind::<SearchReq, SearchResp>(&mut l, &inner, "ccm:search");
    bind::<StrArg, CommandsResp>(&mut l, &inner, "ccm:commands-list");
    bind::<StrArg, NotesResp>(&mut l, &inner, "ccm:notes-read");
    bind::<NotesWriteReq, NotesResp>(&mut l, &inner, "ccm:notes-write");
}
