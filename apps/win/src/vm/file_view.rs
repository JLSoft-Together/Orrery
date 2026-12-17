use super::channels::{ChannelError, Channels};
use super::files::{FileError, FileRead, FileSource};
use serde_json::{Value, json};
use std::sync::Arc;

pub const IMAGE_EXT: [&str; 9] = ["png", "jpg", "jpeg", "gif", "webp", "svg", "ico", "bmp", "avif"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Code,
    Markdown,
    Json,
    Yaml,
    Image,
}

pub fn ext_of(path: &str) -> String {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path).to_lowercase();
    match name.rfind('.') {
        Some(i) if i > 0 => name[i + 1..].to_owned(),
        _ => String::new(),
    }
}

pub fn kind_of(path: &str) -> FileKind {
    let ext = ext_of(path);
    match ext.as_str() {
        "md" | "markdown" | "mdown" => FileKind::Markdown,
        "json" => FileKind::Json,
        "yaml" | "yml" => FileKind::Yaml,
        e if IMAGE_EXT.contains(&e) => FileKind::Image,
        _ => FileKind::Code,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Loaded {
    Text(String),
    Image(String, u64),
    Binary(u64),
    TooLarge(u64),
}

pub fn parse_reply(v: &Value) -> Result<Loaded, FileError> {
    let size = v.get("size").and_then(Value::as_u64).unwrap_or(0);
    match v.get("kind").and_then(Value::as_str) {
        Some("text") => Ok(Loaded::Text(v.get("text").and_then(Value::as_str).unwrap_or_default().to_owned())),
        Some("image") => Ok(Loaded::Image(v.get("path").and_then(Value::as_str).unwrap_or_default().to_owned(), size)),
        Some("binary") => Ok(Loaded::Binary(size)),
        Some("too-large") => Ok(Loaded::TooLarge(size)),
        Some("missing") => Err(FileError::NotFound),
        Some("denied") => Err(FileError::Denied),
        _ => Err(FileError::Unavailable),
    }
}

fn io_kind(e: &std::io::Error) -> FileError {
    match e.kind() {
        std::io::ErrorKind::NotFound => FileError::NotFound,
        std::io::ErrorKind::PermissionDenied => FileError::Denied,
        _ => FileError::Unavailable,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadError {
    File(FileError),
    NotReady,
}

pub fn not_ready(e: &ChannelError) -> bool {
    match e {
        ChannelError::Offline => true,
        ChannelError::Failed(m) => m.contains("not ready"),
        ChannelError::NotPorted(_) => false,
    }
}

pub fn read_view(hub: Option<Arc<dyn Channels>>, src: &dyn FileSource, path: &str, limit: u64) -> Result<Loaded, ReadError> {
    if let Some(h) = hub {
        match h.call("ccm:read-file", &[json!(path)]) {
            Err(ChannelError::NotPorted(_)) if src.is_sample() => {}
            Ok(v) => return parse_reply(&v).map_err(ReadError::File),
            Err(e) if not_ready(&e) => return Err(ReadError::NotReady),
            Err(_) => return Err(ReadError::File(FileError::Unavailable)),
        }
    }
    if kind_of(path) == FileKind::Image {
        if src.is_sample() {
            return Err(ReadError::File(FileError::Unavailable));
        }
        let meta = std::fs::metadata(path).map_err(|e| ReadError::File(io_kind(&e)))?;
        return Ok(Loaded::Image(path.to_owned(), meta.len()));
    }
    Ok(match src.read(path, limit).map_err(ReadError::File)? {
        FileRead::Text(t) => Loaded::Text(t),
        FileRead::Binary(n) => Loaded::Binary(n),
        FileRead::TooLarge(n) => Loaded::TooLarge(n),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::channels::FakeChannels;

    #[test]
    fn kinds_follow_the_extension() {
        assert_eq!(kind_of("/a/README.MD"), FileKind::Markdown);
        assert_eq!(kind_of("C:\\a\\x.yml"), FileKind::Yaml);
        assert_eq!(kind_of("/a/x.json"), FileKind::Json);
        assert_eq!(kind_of("/a/x.AVIF"), FileKind::Image);
        assert_eq!(kind_of("/a/.json"), FileKind::Code);
        assert_eq!(kind_of("/a/Makefile"), FileKind::Code);
    }

    #[test]
    fn reply_kinds_map_to_loaded_or_error() {
        assert_eq!(parse_reply(&json!({"kind": "text", "text": "hi"})), Ok(Loaded::Text("hi".into())));
        assert_eq!(parse_reply(&json!({"kind": "image", "path": "/r/a.png", "size": 9})), Ok(Loaded::Image("/r/a.png".into(), 9)));
        assert_eq!(parse_reply(&json!({"kind": "binary", "size": 5})), Ok(Loaded::Binary(5)));
        assert_eq!(parse_reply(&json!({"kind": "too-large", "size": 3000000})), Ok(Loaded::TooLarge(3_000_000)));
        assert_eq!(parse_reply(&json!({"kind": "missing"})), Err(FileError::NotFound));
        assert_eq!(parse_reply(&json!({"kind": "denied"})), Err(FileError::Denied));
        assert_eq!(parse_reply(&Value::Null), Err(FileError::Unavailable));
    }

    struct Spy(std::sync::atomic::AtomicUsize);

    impl FileSource for Spy {
        fn list(&self, _: &str) -> Result<Vec<crate::vm::files::FileEntry>, FileError> {
            Ok(Vec::new())
        }

        fn read(&self, _: &str, _: u64) -> Result<FileRead, FileError> {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(FileRead::Text("local".into()))
        }
    }

    #[test]
    fn with_a_hub_the_disk_is_never_read_and_errors_are_states() {
        let spy = Spy(std::sync::atomic::AtomicUsize::new(0));
        let hub = |f: FakeChannels| -> Option<Arc<dyn Channels>> { Some(Arc::new(f)) };
        let denied = Arc::new(FakeChannels::default().with("ccm:read-file", json!({"kind": "denied"})));
        let d: Arc<dyn Channels> = denied.clone();
        assert_eq!(read_view(Some(d), &spy, "/r/a.rs", 10), Err(ReadError::File(FileError::Denied)));
        assert_eq!(denied.called("ccm:read-file"), 1);
        assert_eq!(read_view(hub(FakeChannels::default()), &spy, "/r/a.rs", 10), Err(ReadError::File(FileError::Unavailable)));
        assert_eq!(read_view(Some(Arc::new(crate::vm::channels::OfflineChannels)), &spy, "/r/a.rs", 10), Err(ReadError::NotReady));
        assert_eq!(read_view(hub(FakeChannels::default().failing("ccm:read-file", ChannelError::Failed("x".into()))), &spy, "/r/a.rs", 10), Err(ReadError::File(FileError::Unavailable)));
        assert_eq!(read_view(hub(FakeChannels::default().failing("ccm:read-file", ChannelError::Failed("preview gate not ready".into()))), &spy, "/r/a.rs", 10), Err(ReadError::NotReady));
        assert_eq!(spy.0.load(std::sync::atomic::Ordering::SeqCst), 0, "no hub error may fall back to the disk");
        assert!(matches!(read_view(None, &spy, "/r/a.rs", 10), Ok(Loaded::Text(t)) if t == "local"));
        assert_eq!(spy.0.load(std::sync::atomic::Ordering::SeqCst), 1);
    }
}
