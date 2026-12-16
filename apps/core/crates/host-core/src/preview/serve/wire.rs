use super::*;

pub(super) fn bad_segment(s: &str) -> bool {
    s == "." || s == ".." || s.contains('\0') || s.contains('/') || s.contains('\\') || (cfg!(windows) && s.contains(':'))
}

pub(super) fn rel_url(root: &str, real: &str) -> String {
    relative(root, real).split(MAIN_SEPARATOR).filter(|s| !s.is_empty()).map(encode_component).collect::<Vec<_>>().join("/")
}

pub(super) fn new_token() -> Option<String> {
    crate::config::try_random_hex(16).ok()
}

pub(super) fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        206 => "Partial Content",
        301 => "Moved Permanently",
        307 => "Temporary Redirect",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        416 => "Range Not Satisfiable",
        _ => "Internal Server Error",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub url: String,
    pub root: String,
    pub token: String,
}

#[derive(Debug, Default)]
pub struct Request {
    pub method: String,
    pub target: String,
    pub headers: HashMap<String, String>,
}

impl Request {
    pub fn parse(head: &str) -> Option<Request> {
        let mut lines = head.split("\r\n");
        let mut first = lines.next()?.split(' ');
        let (method, target, version) = (first.next()?, first.next()?, first.next()?);
        if !version.starts_with("HTTP/1.") || first.next().is_some() {
            return None;
        }
        let mut headers = HashMap::new();
        for line in lines.take_while(|l| !l.is_empty()) {
            let (k, v) = line.split_once(':')?;
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_owned());
        }
        Some(Request { method: method.to_owned(), target: target.to_owned(), headers })
    }

    pub(super) fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Body {
    Empty,
    Text(String),
    File { path: String, start: u64, len: u64 },
}

#[derive(Debug)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Body,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
}

pub(super) fn base_headers(content_type: &str, corp: &str) -> Vec<(String, String)> {
    vec![
        ("Cache-Control".into(), "no-store".into()),
        ("X-Content-Type-Options".into(), "nosniff".into()),
        ("Cross-Origin-Resource-Policy".into(), corp.into()),
        ("Content-Type".into(), content_type.into()),
    ]
}

pub(super) fn plain(status: u16, extra: &[(&str, String)]) -> Response {
    let mut headers = base_headers("text/plain; charset=utf-8", "same-origin");
    headers.extend(extra.iter().map(|(k, v)| ((*k).to_owned(), v.clone())));
    let body = if status >= 400 { Body::Text(format!("{status}\n")) } else { Body::Empty };
    Response { status, headers, body }
}
