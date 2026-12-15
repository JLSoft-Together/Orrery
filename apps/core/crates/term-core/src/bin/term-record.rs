use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use term_core::client::{AttachMode, Endpoint, Launch, PtyClient, SpawnSpec};
use term_core::record::{capture, Recording, Stop};

const USAGE: &str = "term-record --url ws://127.0.0.1:PORT/pty --token TOKEN --case NAME [--out DIR]
  (--attach ID [--own] | --spawn PRESET [--name N] [--cwd DIR])
  [--cols 80] [--rows 24] [--scrollback 3000]
  [--send TEXT]... [--send-delay-ms 300]
  [--until exit|idle:MS|secs:N]
  --send understands \\r \\n \\t \\e \\xNN \\\\ escapes";

struct Args {
    url: String,
    token: String,
    case: String,
    out: PathBuf,
    attach: Option<String>,
    own: bool,
    spawn: Option<String>,
    name: Option<String>,
    cwd: Option<String>,
    cols: u16,
    rows: u16,
    scrollback: usize,
    sends: Vec<String>,
    send_delay: Duration,
    stop: Stop,
}

fn parse_stop(v: &str) -> Result<Stop, String> {
    if v == "exit" {
        return Ok(Stop::Exit);
    }
    let num = |s: &str| s.parse::<u64>().map_err(|_| format!("--until sai: {v}"));
    if let Some(ms) = v.strip_prefix("idle:") {
        return Ok(Stop::Idle(Duration::from_millis(num(ms)?)));
    }
    if let Some(s) = v.strip_prefix("secs:") {
        return Ok(Stop::Total(Duration::from_secs(num(s)?)));
    }
    Err(format!("--until sai: {v}"))
}

fn unescape(text: &str) -> Vec<u8> {
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\\' || i + 1 >= b.len() {
            out.push(b[i]);
            i += 1;
            continue;
        }
        i += 1;
        match b[i] {
            b'r' => out.push(b'\r'),
            b'n' => out.push(b'\n'),
            b't' => out.push(b'\t'),
            b'e' => out.push(0x1b),
            b'\\' => out.push(b'\\'),
            b'x' if i + 2 < b.len() && text.is_char_boundary(i + 3) => match u8::from_str_radix(&text[i + 1..i + 3], 16) {
                Ok(v) => {
                    out.push(v);
                    i += 2;
                }
                Err(_) => out.extend_from_slice(b"\\x"),
            },
            other => {
                out.push(b'\\');
                out.push(other);
            }
        }
        i += 1;
    }
    out
}

fn parse(argv: Vec<String>) -> Result<Args, String> {
    let mut a = Args {
        url: String::new(),
        token: String::new(),
        case: String::new(),
        out: PathBuf::from("tests/fixtures/bytes"),
        attach: None,
        own: false,
        spawn: None,
        name: None,
        cwd: None,
        cols: 80,
        rows: 24,
        scrollback: 3000,
        sends: Vec::new(),
        send_delay: Duration::from_millis(300),
        stop: Stop::Idle(Duration::from_millis(1500)),
    };
    let mut it = argv.into_iter();
    while let Some(flag) = it.next() {
        if flag == "--own" {
            a.own = true;
            continue;
        }
        let v = it.next().ok_or_else(|| format!("{flag} thiếu giá trị"))?;
        let num = |v: &str| v.parse::<u64>().map_err(|_| format!("{flag} sai: {v}"));
        match flag.as_str() {
            "--url" => a.url = v,
            "--token" => a.token = v,
            "--case" => a.case = v,
            "--out" => a.out = PathBuf::from(v),
            "--attach" => a.attach = Some(v),
            "--spawn" => a.spawn = Some(v),
            "--name" => a.name = Some(v),
            "--cwd" => a.cwd = Some(v),
            "--cols" => a.cols = num(&v)? as u16,
            "--rows" => a.rows = num(&v)? as u16,
            "--scrollback" => a.scrollback = num(&v)? as usize,
            "--send" => a.sends.push(v),
            "--send-delay-ms" => a.send_delay = Duration::from_millis(num(&v)?),
            "--until" => a.stop = parse_stop(&v)?,
            other => return Err(format!("cờ lạ {other}")),
        }
    }
    if a.url.is_empty() || a.token.is_empty() || a.case.is_empty() {
        return Err("thiếu --url / --token / --case".into());
    }
    if a.attach.is_some() == a.spawn.is_some() {
        return Err("chọn đúng 1 trong --attach / --spawn".into());
    }
    if a.case.contains(['/', '\\']) || a.case.starts_with('.') {
        return Err("--case không được chứa đường dẫn".into());
    }
    Ok(a)
}

async fn run(a: Args) -> Result<(), String> {
    let endpoint = Endpoint { url: a.url.clone(), protocol: format!("ccm.pty.{}", a.token) };
    let (launch, source) = match (&a.attach, &a.spawn) {
        (Some(id), _) => {
            let mode = if a.own { AttachMode::Own } else { AttachMode::View };
            (Launch::Attach { id: id.clone(), mode }, "pty-view")
        }
        (_, Some(preset)) => {
            let spec = SpawnSpec { preset: preset.clone(), name: a.name.clone(), cwd: a.cwd.clone(), ..SpawnSpec::default() };
            (Launch::Spawn(Box::new(spec)), "pty-spawn")
        }
        _ => unreachable!(),
    };
    let handle = tokio::runtime::Handle::current();
    let (client, mut rx) = PtyClient::connect(&handle, endpoint, launch, a.cols, a.rows);
    let mut rec = Recording::new(a.cols, a.rows, source);
    rec.scrollback = a.scrollback;
    let typing = async {
        tokio::time::sleep(a.send_delay).await;
        for s in &a.sends {
            client.input(&unescape(s));
            tokio::time::sleep(a.send_delay).await;
        }
        std::future::pending::<()>().await
    };
    tokio::select! {
        _ = capture(&mut rx, &mut rec, a.stop) => {}
        _ = typing => {}
    }
    client.detach();
    if rec.bytes.is_empty() {
        return Err("không ghi được byte nào".into());
    }
    rec.write(&a.out, &a.case).map_err(|e| e.to_string())?;
    eprintln!("ghi {} byte, {} step -> {}", rec.bytes.len(), rec.steps.len(), a.out.join(&a.case).display());
    Ok(())
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let args = match parse(argv) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let rt = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    match rt.block_on(run(args)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescape_handles_control_and_hex() {
        assert_eq!(unescape("a\\r\\n\\e[0m\\x41\\\\"), b"a\r\n\x1b[0mA\\".to_vec());
        assert_eq!(unescape("\\xZZ\\q"), b"\\x".iter().chain(b"ZZ\\q").copied().collect::<Vec<u8>>());
    }

    #[test]
    fn stop_and_args_parse() {
        assert_eq!(parse_stop("exit"), Ok(Stop::Exit));
        assert_eq!(parse_stop("idle:250"), Ok(Stop::Idle(Duration::from_millis(250))));
        assert_eq!(parse_stop("secs:3"), Ok(Stop::Total(Duration::from_secs(3))));
        assert!(parse_stop("x").is_err());
        let v = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert!(parse(v(&["--url", "u", "--token", "t", "--case", "c"])).is_err());
        assert!(parse(v(&["--url", "u", "--token", "t", "--case", "../c", "--spawn", "shell"])).is_err());
        assert!(parse(v(&["--url", "u", "--token", "t", "--case", "c", "--spawn", "shell", "--attach", "x"])).is_err());
        assert!(parse(v(&["--url", "u", "--token", "t", "--case", "c", "--spawn", "shell"])).is_ok());
    }
}
