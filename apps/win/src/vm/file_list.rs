use super::channels::{ChannelError, Channels, bool_of, str_of};
use super::file_view::{ReadError, not_ready};
use super::files::{FileEntry, FileError, FileSource, join, sort_entries};
use serde_json::{Value, json};
use std::sync::Arc;

fn rows_of(dir: &str, rows: &[Value]) -> Vec<FileEntry> {
    let entry = |r: &Value| {
        let name = str_of(r, "name")?.to_owned();
        Some(FileEntry { path: join(dir, &name), name, is_dir: bool_of(r, "directory") && !bool_of(r, "outOfRoot"), size: None })
    };
    sort_entries(rows.iter().filter_map(entry).collect())
}

fn why_nothing(hub: &dyn Channels, root: &str) -> ReadError {
    match hub.call("ccm:project-root", &[json!(root)]) {
        Ok(Value::Null) => ReadError::File(FileError::Denied),
        Ok(_) => ReadError::File(FileError::NotFound),
        Err(e) if not_ready(&e) => ReadError::NotReady,
        Err(_) => ReadError::File(FileError::Unavailable),
    }
}

pub fn list_view(hub: Option<&Arc<dyn Channels>>, src: &dyn FileSource, root: &str, dir: &str) -> Result<Vec<FileEntry>, ReadError> {
    let Some(hub) = hub else { return src.list(dir).map_err(ReadError::File) };
    match hub.call("ccm:list-dir", &[json!({"root": root, "dir": dir})]) {
        Ok(Value::Array(rows)) => Ok(rows_of(dir, &rows)),
        Ok(_) => Err(why_nothing(&**hub, root)),
        Err(ChannelError::NotPorted(_)) if src.is_sample() => src.list(dir).map_err(ReadError::File),
        Err(e) if not_ready(&e) => Err(ReadError::NotReady),
        Err(_) => Err(ReadError::File(FileError::Unavailable)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::channels::{FakeChannels, OfflineChannels};
    use crate::vm::files::LocalFileSource;

    fn list(f: impl Channels + 'static) -> Result<Vec<FileEntry>, ReadError> {
        let hub: Arc<dyn Channels> = Arc::new(f);
        list_view(Some(&hub), &LocalFileSource, env!("CARGO_MANIFEST_DIR"), env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn with_a_hub_the_disk_is_never_listed() {
        let null = |root: Value| FakeChannels::default().with("ccm:list-dir", Value::Null).with("ccm:project-root", root);
        assert_eq!(list(null(Value::Null)), Err(ReadError::File(FileError::Denied)));
        assert_eq!(list(null(json!({"root": "/r"}))), Err(ReadError::File(FileError::NotFound)));
        assert_eq!(list(OfflineChannels), Err(ReadError::NotReady));
        assert_eq!(list(FakeChannels::default()), Err(ReadError::File(FileError::Unavailable)));
        let wait = FakeChannels::default().with("ccm:list-dir", Value::Null).failing("ccm:project-root", ChannelError::Failed("preview gate not ready".into()));
        assert_eq!(list(wait), Err(ReadError::NotReady));
        assert!(list_view(None, &LocalFileSource, "", env!("CARGO_MANIFEST_DIR")).is_ok_and(|l| l.iter().any(|e| e.name == "src")));
    }

    #[test]
    fn rows_keep_the_asked_folder_and_links_that_leave_the_root_do_not_open() {
        let rows = [json!({"name": "b.rs", "path": "X", "directory": false, "outOfRoot": false}), json!({"name": "src", "directory": true, "outOfRoot": false}), json!({"name": "away", "directory": true, "outOfRoot": true}), json!({"name": ".git", "directory": true}), json!(3)];
        let got = rows_of("/r", &rows);
        assert_eq!(got.iter().map(|e| (e.name.as_str(), e.is_dir)).collect::<Vec<_>>(), [("src", true), ("away", false), ("b.rs", false)]);
        assert_eq!(got[2].path, join("/r", "b.rs"));
    }
}
