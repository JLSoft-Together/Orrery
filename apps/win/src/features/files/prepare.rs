use super::md_rows::{MdDoc, md_doc};
use super::parsed::{Parsed, parse_json};
use super::tree::split_lines;
use super::view::Viewer;
use super::yaml::parse_yaml;
use crate::ui::kit::{DiffItem, MinimapRow, MinimapTone, text_items, widest_line};
use crate::ui::syntax::CodeSyntax;
use crate::vm::channels::Channels;
use crate::vm::file_view::{FileKind, Loaded, ReadError, kind_of, read_view};
use crate::vm::files::{FileError, FileSource, READ_LIMIT};
use crate::vm::image_load::{ImageIssue, decode_image, read_image};
use core_vm::markdown::layout_local;
use gpui::RenderImage;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

pub(super) struct Prepared {
    pub stamp: u64,
    pub viewer: Viewer,
    pub kind: FileKind,
    pub lines: Vec<String>,
    pub items: Vec<DiffItem>,
    pub syntax: CodeSyntax,
    pub widest: usize,
    pub mini: Vec<MinimapRow>,
    pub md: Option<MdDoc>,
    pub data: Option<Result<Parsed, String>>,
    pub picture: Option<Arc<RenderImage>>,
}

fn stamp_of(tag: &str, data: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    tag.hash(&mut h);
    data.hash(&mut h);
    h.finish()
}

fn bare(stamp: u64, viewer: Viewer, kind: FileKind) -> Prepared {
    Prepared { stamp, viewer, kind, lines: Vec::new(), items: Vec::new(), syntax: CodeSyntax::new("", ""), widest: 0, mini: Vec::new(), md: None, data: None, picture: None }
}

fn image_issue(issue: ImageIssue) -> Viewer {
    match issue {
        ImageIssue::TooBig(bytes) => Viewer::ImageLimit { bytes, width: 0, height: 0 },
        ImageIssue::Pixels(width, height, bytes) => Viewer::ImageLimit { bytes, width, height },
        ImageIssue::Unsupported(bytes) => Viewer::ImageUnsupported(bytes),
        ImageIssue::Unreadable => Viewer::Failed(FileError::Unavailable),
    }
}

fn picture(real: &str, known: Option<u64>) -> Option<Prepared> {
    let data = read_image(real);
    let stamp = match &data {
        Ok(bytes) => stamp_of("image", bytes),
        Err(issue) => stamp_of("image-issue", format!("{issue:?}")),
    };
    if known == Some(stamp) {
        return None;
    }
    let done = data.and_then(|bytes| decode_image(real, &bytes));
    Some(match done {
        Ok(p) => Prepared { picture: Some(p.image), ..bare(stamp, Viewer::Image(p.info), FileKind::Image) },
        Err(issue) => bare(stamp, image_issue(issue), FileKind::Image),
    })
}

fn text(path: &str, text: &str, stamp: u64, kind: FileKind) -> Prepared {
    let lines = split_lines(text);
    let widest = widest_line(&lines);
    let items = text_items(&lines);
    let mini = lines.iter().map(|l| MinimapRow::of_line(l, MinimapTone::Plain)).collect();
    let md = (kind == FileKind::Markdown).then(|| md_doc(layout_local(text)));
    let data = match kind {
        FileKind::Json => Some(parse_json(text)),
        FileKind::Yaml => Some(parse_yaml(text)),
        _ => None,
    };
    Prepared { stamp, viewer: Viewer::Text, kind, syntax: CodeSyntax::new(path, text), items, lines, widest, mini, md, data, picture: None }
}

pub(super) fn prepare_if_new(hub: Option<Arc<dyn Channels>>, src: Arc<dyn FileSource>, path: &str, known: Option<u64>) -> Option<Prepared> {
    let kind = kind_of(path);
    let (stamp, viewer) = match read_view(hub, &*src, path, READ_LIMIT) {
        Ok(Loaded::Image(real, _)) => return picture(&real, known),
        Ok(Loaded::Text(body)) => {
            let stamp = stamp_of("text", &body);
            return (known != Some(stamp)).then(|| text(path, &body, stamp, kind));
        }
        Ok(Loaded::Binary(n)) => (stamp_of("binary", n), Viewer::Binary(n)),
        Ok(Loaded::TooLarge(n)) => (stamp_of("large", n), Viewer::TooLarge(n)),
        Err(ReadError::File(e)) => (stamp_of("error", format!("{e:?}")), Viewer::Failed(e)),
        Err(ReadError::NotReady) => (stamp_of("error", "not ready"), Viewer::NotReady),
    };
    (known != Some(stamp)).then(|| bare(stamp, viewer, kind))
}

pub(super) fn prepare(hub: Option<Arc<dyn Channels>>, src: Arc<dyn FileSource>, path: &str) -> Prepared {
    prepare_if_new(hub, src, path, None).unwrap_or_else(|| bare(0, Viewer::Failed(FileError::Unavailable), kind_of(path)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::channels::FakeChannels;
    use crate::vm::files::SampleFileSource;
    use serde_json::{Value, json};

    fn hub(f: FakeChannels) -> Option<Arc<dyn Channels>> {
        Some(Arc::new(f))
    }

    fn run(f: FakeChannels, path: &str) -> Prepared {
        prepare(hub(f), Arc::new(SampleFileSource), path)
    }

    #[test]
    fn markdown_is_laid_out_and_keeps_links_as_written() {
        let f = FakeChannels::default().with("ccm:read-file", json!({"kind": "text", "text": "# Hi\n\n[next](docs/n.md) and [web](https://a.dev)\n"}));
        let p = run(f, "/r/README.md");
        assert_eq!((p.viewer.clone(), p.kind), (Viewer::Text, FileKind::Markdown));
        let blocks = p.md.expect("blocks").blocks;
        let links = core_vm::markdown::links(&blocks);
        assert_eq!(links.len(), 2);
        assert_eq!(links[0].1, "docs/n.md");
        assert_eq!(links[1].1, "https://a.dev");
        assert_eq!(p.lines.len(), 4);
    }

    #[test]
    fn json_and_yaml_parse_in_the_background_and_report_errors() {
        let ok = run(FakeChannels::default().with("ccm:read-file", json!({"kind": "text", "text": "{\"a\": [1, 2]}"})), "/r/a.json");
        assert_eq!(ok.data.expect("data").expect("ok").value["a"][1], json!(2));
        let bad = run(FakeChannels::default().with("ccm:read-file", json!({"kind": "text", "text": "{oops"})), "/r/a.json");
        assert!(bad.data.expect("data").is_err());
        let y = run(FakeChannels::default().with("ccm:read-file", json!({"kind": "text", "text": "a:\n  - 1\n"})), "/r/c.yml");
        assert_eq!(y.data.expect("data").expect("ok").value, json!({"a": [1]}));
        let code = run(FakeChannels::default().with("ccm:read-file", json!({"kind": "text", "text": "fn x() {}"})), "/r/a.rs");
        assert!(code.md.is_none() && code.data.is_none());
    }

    #[test]
    fn states_map_to_viewers() {
        let v = |reply: Value, path: &str| run(FakeChannels::default().with("ccm:read-file", reply), path).viewer;
        assert_eq!(v(json!({"kind": "binary", "size": 9}), "/r/a.bin"), Viewer::Binary(9));
        assert_eq!(v(json!({"kind": "too-large", "size": 3000000}), "/r/a.txt"), Viewer::TooLarge(3_000_000));
        assert_eq!(v(json!({"kind": "missing"}), "/r/a.txt"), Viewer::Failed(FileError::NotFound));
        assert_eq!(v(json!({"kind": "denied"}), "/r/a.txt"), Viewer::Failed(FileError::Denied));
        assert_eq!(v(Value::Null, "/r/a.txt"), Viewer::Failed(FileError::Unavailable));
    }

    #[test]
    fn images_are_decoded_and_capped() {
        let dir = std::env::temp_dir().join(format!("orrery-prep-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let png = dir.join("p.png").to_string_lossy().into_owned();
        image::RgbaImage::new(30, 20).save(&png).expect("png");
        let p = run(FakeChannels::default().with("ccm:read-file", json!({"kind": "image", "path": png, "size": 100})), "/r/p.png");
        assert!(matches!(&p.viewer, Viewer::Image(i) if (i.width, i.height) == (30, 20)));
        assert_eq!((p.lines.len(), p.picture.map(|i| i.frame_count())), (0, Some(1)));
        let big = dir.join("b.svg");
        std::fs::write(&big, vec![b'x'; (crate::vm::image_load::SVG_MAX_BYTES + 1) as usize]).expect("big");
        let p = run(FakeChannels::default().with("ccm:read-file", json!({"kind": "image", "path": big.to_string_lossy(), "size": 1})), "/r/b.svg");
        assert!(matches!(p.viewer, Viewer::ImageLimit { .. }));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_same_content_is_not_prepared_twice() {
        let again = |reply: Value, path: &str| {
            let f = || hub(FakeChannels::default().with("ccm:read-file", reply.clone()));
            let first = prepare(f(), Arc::new(SampleFileSource), path);
            prepare_if_new(f(), Arc::new(SampleFileSource), path, Some(first.stamp)).is_none()
        };
        assert!(again(json!({"kind": "text", "text": "a"}), "/r/a.md"));
        assert!(again(json!({"kind": "denied"}), "/r/a.md"));
        let old = run(FakeChannels::default().with("ccm:read-file", json!({"kind": "text", "text": "a"})), "/r/a.md").stamp;
        let new = prepare_if_new(hub(FakeChannels::default().with("ccm:read-file", json!({"kind": "text", "text": "b"}))), Arc::new(SampleFileSource), "/r/a.md", Some(old));
        assert_eq!(new.map(|p| p.lines), Some(vec!["b".to_owned()]));
    }
}
