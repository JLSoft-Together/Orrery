use std::time::{SystemTime, UNIX_EPOCH};

use core_vm::http_file::{build_request, env_names, env_vars, is_http_file, is_secret_name, parse_env_file, parse_http_file, pretty_json, status_tone, HttpEnvs};

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct HttpItemDto {
    pub method: String,
    pub label: String,
    pub start_line: u64,
    pub end_line: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct HttpPairDto {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct HttpBuiltDto {
    pub method: String,
    pub url: String,
    pub headers: Vec<HttpPairDto>,
    pub body: String,
    pub missing: Vec<String>,
}

fn envs(text: Option<String>) -> Option<HttpEnvs> {
    text.and_then(|t| parse_env_file(&t))
}

fn dynamic(name: &str) -> Option<String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    match name {
        "$timestamp" => Some(now.as_secs().to_string()),
        "$randomInt" => Some((now.subsec_nanos() % 1000).to_string()),
        "$guid" | "$uuid" => {
            let n = now.as_nanos();
            let (a, b) = ((n >> 64) as u64, n as u64);
            Some(format!("{:08x}-{:04x}-4{:03x}-a{:03x}-{:012x}", (b >> 32) as u32, (b >> 16) as u16, (a & 0xfff) as u16, (b & 0xfff) as u16, b.wrapping_mul(0x9e37_79b9_7f4a_7c15) & 0xffff_ffff_ffff))
        }
        _ => None,
    }
}

#[uniffi::export]
pub fn http_is_file(path: String) -> bool {
    is_http_file(&path)
}

#[uniffi::export]
pub fn http_items(text: String) -> Vec<HttpItemDto> {
    parse_http_file(&text)
        .requests
        .into_iter()
        .map(|r| HttpItemDto { method: r.method, label: r.name.unwrap_or(r.url), start_line: r.start_line as u64, end_line: r.end_line as u64 })
        .collect()
}

#[uniffi::export]
pub fn http_env_list(public: Option<String>, private: Option<String>) -> Vec<String> {
    let (a, b) = (envs(public), envs(private));
    env_names(&[a.as_ref(), b.as_ref()])
}

#[uniffi::export]
pub fn http_env_valid(text: String) -> bool {
    parse_env_file(&text).is_some()
}

#[uniffi::export]
pub fn http_build(text: String, index: u64, public: Option<String>, private: Option<String>, env: Option<String>) -> Option<HttpBuiltDto> {
    let file = parse_http_file(&text);
    let req = file.requests.get(usize::try_from(index).ok()?)?;
    let (a, b) = (envs(public), envs(private));
    let built = build_request(req, &file.vars, &env_vars(a.as_ref(), b.as_ref(), env.as_deref()), &dynamic);
    Some(HttpBuiltDto {
        method: built.method,
        url: built.url,
        headers: built.headers.into_iter().map(|(name, value)| HttpPairDto { name, value }).collect(),
        body: built.body,
        missing: built.missing,
    })
}

#[uniffi::export]
pub fn http_pretty(body: String, content_type: Option<String>) -> Option<String> {
    pretty_json(&body, content_type.as_deref())
}

#[uniffi::export]
pub fn http_status_tone(status: f64) -> String {
    status_tone(status).to_owned()
}

#[uniffi::export]
pub fn http_header_secret(name: String) -> bool {
    is_secret_name(&name) || name.eq_ignore_ascii_case("set-cookie") || name.eq_ignore_ascii_case("cookie")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_build_with_env_values_and_report_missing_ones() {
        let text = "@v=1\n### one\nGET {{host}}/a?v={{v}}\nX-Key: {{k}}\n".to_owned();
        let public = Some(r#"{"dev":{"host":"http://x"}}"#.to_owned());
        assert_eq!(http_env_list(public.clone(), None), vec!["dev".to_owned()]);
        let built = http_build(text.clone(), 0, public, None, Some("dev".into())).unwrap();
        assert_eq!((built.url.as_str(), built.missing), ("http://x/a?v=1", vec!["k".to_owned()]));
        assert_eq!(http_items(text.clone()).len(), 1);
        assert!(http_build(text, 4, None, None, None).is_none());
        assert!(!http_env_valid("nope".into()));
    }

    #[test]
    fn secret_headers_and_tones() {
        assert!(http_header_secret("Set-Cookie".into()) && http_header_secret("Authorization".into()) && !http_header_secret("Accept".into()));
        assert_eq!((http_status_tone(404.0).as_str(), http_status_tone(201.0).as_str()), ("warning", "success"));
    }
}
