use std::io::Write;
use std::time::{Duration, Instant};
use windows_sys::Win32::System::Console::{GetConsoleScreenBufferInfo, GetStdHandle, CONSOLE_SCREEN_BUFFER_INFO, STD_OUTPUT_HANDLE};

fn line(i: u64) -> String {
    let c = 31 + (i % 7);
    format!("\x1b[{c}m{i:09}\x1b[0m worker-{:02} request id={:08x} path=/api/v1/items/{} status=200 took={}ms \x1b[2mcache=hit\x1b[0m\r\n", i % 24, i.wrapping_mul(2654435761) as u32, i % 977, 3 + i % 41)
}

pub fn gen_file(path: &str, mb: u64) -> std::io::Result<()> {
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(path)?);
    let target = mb * 1024 * 1024;
    let (mut written, mut i) = (0u64, 0u64);
    while written < target {
        let l = format!("2026-12-10T08:{:02}:{:02}.{:03}Z INFO  worker-{:02} request id={:08x} path=/api/v1/items/{} status=200 took={}ms user=u{}\n", (i / 3600) % 60, (i / 60) % 60, i % 1000, i % 24, i.wrapping_mul(2654435761) as u32, i % 977, 3 + i % 41, i % 313);
        out.write_all(l.as_bytes())?;
        written += l.len() as u64;
        i += 1;
    }
    out.flush()
}

pub fn rate(bytes_per_sec: u64, secs: u64) {
    let mut out = std::io::stdout().lock();
    let start = Instant::now();
    let (mut sent, mut i) = (0u64, 0u64);
    while start.elapsed() < Duration::from_secs(secs) {
        let due = (start.elapsed().as_secs_f64() * bytes_per_sec as f64) as u64;
        let mut chunk = String::new();
        while sent + (chunk.len() as u64) < due && chunk.len() < 64 * 1024 {
            chunk.push_str(&line(i));
            i += 1;
        }
        if chunk.is_empty() {
            std::thread::sleep(Duration::from_millis(4));
            continue;
        }
        sent += chunk.len() as u64;
        if out.write_all(chunk.as_bytes()).and_then(|_| out.flush()).is_err() {
            return;
        }
    }
}

fn console_size() -> (u16, u16) {
    unsafe {
        let h = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut info: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        if GetConsoleScreenBufferInfo(h, &mut info) != 0 {
            return ((info.srWindow.Right - info.srWindow.Left + 1) as u16, (info.srWindow.Bottom - info.srWindow.Top + 1) as u16);
        }
    }
    (80, 24)
}

fn frame(cols: u16, rows: u16) -> String {
    let c = usize::from(cols);
    let top = format!("\u{250c}{:\u{2500}<w$}\u{2510}", " s1 tui ", w = c.saturating_sub(2));
    let label = format!(" {cols}x{rows} ");
    let bottom = format!("\u{2514}{:\u{2500}<w$}\u{2518}", label, w = c.saturating_sub(2));
    format!("\x1b[2J\x1b[1;1H\x1b[1;36m{top}\x1b[0m\x1b[{rows};1H\x1b[1;36m{bottom}\x1b[0m\x1b[2;{}r\x1b[{};1H", rows.saturating_sub(1), rows.saturating_sub(1))
}

pub fn tui(secs: u64) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(b"\x1b[?1049h\x1b[?25l");
    let start = Instant::now();
    let mut size = (0u16, 0u16);
    let mut i = 0u64;
    while start.elapsed() < Duration::from_secs(secs) {
        let now = console_size();
        if now != size {
            size = now;
            let _ = out.write_all(frame(size.0, size.1).as_bytes());
        }
        let spin = ["|", "/", "-", "\\"][(i % 4) as usize];
        let text = format!("\x1b[3{}m{spin} stream {i:07} lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor incididunt\x1b[0m\r\n", 1 + i % 6);
        let _ = out.write_all(text.as_bytes());
        let _ = out.flush();
        i += 1;
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = out.write_all(b"\x1b[?25h\x1b[?1049l");
    let _ = out.flush();
}

pub fn mouse(secs: u64) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(b"\x1b[?1000h\x1b[?1002h\x1b[?1006h\x1b[2J\x1b[1;1Hmouse mode on: alpha beta gamma\r\n");
    let _ = out.flush();
    std::thread::sleep(Duration::from_secs(secs));
}
