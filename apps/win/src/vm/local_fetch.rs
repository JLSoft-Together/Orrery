use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const FETCH_MAX_BYTES: usize = 16 * 1024 * 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
const IO_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, PartialEq)]
pub struct Fetched {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
}

impl Fetched {
    pub fn to_value(&self) -> Value {
        json!({ "path": self.path.to_string_lossy(), "width": self.width, "height": self.height })
    }
}

pub fn prune_dir(dir: &Path, keep: &Path, max_age: Duration) -> usize {
    let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
    let now = std::time::SystemTime::now();
    rd.flatten()
        .filter(|e| e.path() != keep && e.path().extension().is_some_and(|x| x == "png" || x == "part"))
        .filter(|e| e.metadata().and_then(|m| m.modified()).ok().and_then(|t| now.duration_since(t).ok()).is_some_and(|age| age >= max_age))
        .filter(|e| std::fs::remove_file(e.path()).is_ok())
        .count()
}

pub fn split_local_url(url: &str) -> Result<(String, String, String), String> {
    let rest = url.strip_prefix("http://").ok_or("not http")?;
    let (host_port, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = match host_port.strip_prefix('[') {
        Some(r) => match r.split_once(']') {
            Some((h, p)) => (&host_port[..h.len() + 2], p.strip_prefix(':')),
            None => (host_port, None),
        },
        None => host_port.rsplit_once(':').map_or((host_port, None), |(h, p)| (h, Some(p))),
    };
    if !matches!(host, "127.0.0.1" | "localhost" | "[::1]") {
        return Err("not loopback".into());
    }
    if path.contains(['\r', '\n', ' ']) {
        return Err("bad path".into());
    }
    let addr = format!("{host}:{}", port.filter(|p| !p.is_empty()).unwrap_or("80"));
    Ok((addr, host.to_owned(), path.to_owned()))
}

pub fn parse_response(raw: &[u8]) -> Result<&[u8], String> {
    let split = raw.windows(4).position(|w| w == b"\r\n\r\n").ok_or("no header")?;
    let head = String::from_utf8_lossy(&raw[..split]);
    let status = head.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("");
    if status != "200" {
        return Err(format!("http {status}"));
    }
    Ok(&raw[split + 4..])
}

fn download(url: &str) -> Result<Vec<u8>, String> {
    let (addr, host, path) = split_local_url(url)?;
    let sock = addr.to_socket_addrs().map_err(|e| e.to_string())?.next().ok_or("no address")?;
    let mut s = TcpStream::connect_timeout(&sock, CONNECT_TIMEOUT).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(IO_TIMEOUT)).ok();
    s.set_write_timeout(Some(IO_TIMEOUT)).ok();
    s.write_all(format!("GET {path} HTTP/1.0\r\nHost: {host}\r\nConnection: close\r\n\r\n").as_bytes()).map_err(|e| e.to_string())?;
    let mut raw = Vec::new();
    s.take(FETCH_MAX_BYTES as u64 + 8192).read_to_end(&mut raw).map_err(|e| e.to_string())?;
    let body = parse_response(&raw)?;
    if body.len() > FETCH_MAX_BYTES {
        return Err("too large".into());
    }
    Ok(body.to_vec())
}

pub fn write_atomic(dest: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = dest.with_extension("part");
    std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, dest).map_err(|e| e.to_string())
}

pub fn fetch_png(url: &str, dest: &Path) -> Result<Fetched, String> {
    let body = download(url)?;
    let img = image::load_from_memory_with_format(&body, image::ImageFormat::Png).map_err(|e| e.to_string())?;
    write_atomic(dest, &body)?;
    Ok(Fetched { path: dest.to_owned(), width: img.width(), height: img.height() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn png_bytes() -> Vec<u8> {
        let mut out = Vec::new();
        let img = image::RgbaImage::from_pixel(3, 2, image::Rgba([1, 2, 3, 255]));
        image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
        out
    }

    fn serve(body: Vec<u8>, status: &'static str) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut c, _)) = l.accept() {
                let mut buf = [0u8; 512];
                let _ = c.read(&mut buf);
                let _ = c.write_all(format!("HTTP/1.0 {status}\r\nContent-Type: image/png\r\n\r\n").as_bytes());
                let _ = c.write_all(&body);
            }
        });
        format!("http://127.0.0.1:{port}/f/a.png?r=1")
    }

    #[test]
    fn only_loopback_http_urls_are_accepted() {
        assert!(split_local_url("http://127.0.0.1:7/a.png").is_ok());
        assert!(split_local_url("http://localhost:7/a").is_ok());
        assert!(split_local_url("https://127.0.0.1:7/a").is_err());
        assert!(split_local_url("http://example.com/a.png").is_err());
        assert!(split_local_url("http://127.0.0.1:7/a b").is_err());
    }

    #[test]
    fn host_header_keeps_the_whole_ipv6_literal_and_default_port() {
        assert_eq!(split_local_url("http://[::1]:7/a.png").unwrap(), ("[::1]:7".to_owned(), "[::1]".to_owned(), "/a.png".to_owned()));
        assert_eq!(split_local_url("http://[::1]/a").unwrap(), ("[::1]:80".to_owned(), "[::1]".to_owned(), "/a".to_owned()));
        assert_eq!(split_local_url("http://localhost/").unwrap().1, "localhost");
        assert!(split_local_url("http://[::2]:7/a").is_err());
    }

    #[test]
    fn prune_removes_only_old_png_files_and_keeps_the_current_one() {
        let dir = std::env::temp_dir().join(format!("orrery-prune-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (old, keep, other) = (dir.join("a.png"), dir.join("b.png"), dir.join("c.txt"));
        for f in [&old, &keep, &other] {
            std::fs::write(f, b"x").unwrap();
        }
        assert_eq!(prune_dir(&dir, &keep, Duration::from_secs(3600)), 0);
        assert_eq!(prune_dir(&dir, &keep, Duration::ZERO), 1);
        assert!(!old.exists() && keep.exists() && other.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fetch_decodes_and_saves_png_and_rejects_bad_replies() {
        let dir = std::env::temp_dir().join(format!("orrery-fetch-{}", std::process::id()));
        let dest = dir.join("a.png");
        let f = fetch_png(&serve(png_bytes(), "200 OK"), &dest).unwrap();
        assert_eq!((f.width, f.height, dest.exists()), (3, 2, true));
        assert!(fetch_png(&serve(b"nope".to_vec(), "200 OK"), &dir.join("b.png")).is_err());
        assert!(!dir.join("b.png").exists());
        assert_eq!(fetch_png(&serve(png_bytes(), "404 Not Found"), &dir.join("c.png")).unwrap_err(), "http 404");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
