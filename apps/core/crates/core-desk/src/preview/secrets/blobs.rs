use super::walk::Blob;
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::time::Instant;

const SNIFF: u64 = 8000;
const STEP: u64 = 256 * 1024;

pub struct Found {
    pub text: HashSet<Blob>,
    pub complete: bool,
}

struct Cat(Child);

impl Drop for Cat {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn cat(root: &str) -> Option<Cat> {
    let mut cmd = Command::new(crate::git::git_path()?);
    cmd.args(["-C", root, "cat-file", "--batch", "--buffer"]).env("GIT_OPTIONAL_LOCKS", "0").env("GIT_TERMINAL_PROMPT", "0").env("GIT_NO_LAZY_FETCH", "1");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok().map(Cat)
}

enum Seen {
    Text,
    Wide,
    Binary,
}

fn sniff(out: &mut impl BufRead, deadline: Instant) -> Option<Seen> {
    let mut head = Vec::new();
    out.read_until(b'\n', &mut head).ok().filter(|n| *n > 0)?;
    let line = String::from_utf8_lossy(&head);
    let mut tail = line.trim_end().rsplitn(3, ' ');
    let size: u64 = match (tail.next(), tail.next()) {
        (Some(n), Some("blob")) => n.parse().ok()?,
        _ => return None,
    };
    let mut first = Vec::new();
    out.by_ref().take(size.min(SNIFF)).read_to_end(&mut first).ok()?;
    let mut left = size - size.min(SNIFF) + 1;
    while left > 0 {
        if Instant::now() > deadline {
            return None;
        }
        let n = std::io::copy(&mut out.by_ref().take(left.min(STEP)), &mut std::io::sink()).ok().filter(|n| *n > 0)?;
        left -= n;
    }
    Some(match first.as_slice() {
        [0xFF, 0xFE, ..] | [0xFE, 0xFF, ..] => Seen::Wide,
        b if b.contains(&0) => Seen::Binary,
        _ => Seen::Text,
    })
}

pub fn hidden_text(root: &str, blobs: &[Blob], deadline: Instant) -> Found {
    let mut found = Found { text: HashSet::new(), complete: true };
    let want: Vec<&Blob> = blobs.iter().filter(|b| !b.path.contains('\n')).collect();
    found.complete = want.len() == blobs.len();
    if want.is_empty() {
        return found;
    }
    let Some(mut child) = cat(root) else {
        found.complete = false;
        return found;
    };
    let (Some(mut stdin), Some(stdout)) = (child.0.stdin.take(), child.0.stdout.take()) else { return found };
    let specs: String = want.iter().map(|b| if b.commit.is_empty() { format!(":0:{}\n", b.path) } else { format!("{}:{}\n", b.commit, b.path) }).collect();
    let feed = std::thread::spawn(move || {
        let _ = stdin.write_all(specs.as_bytes());
    });
    let mut out = BufReader::with_capacity(64 * 1024, stdout);
    for b in want {
        match sniff(&mut out, deadline) {
            Some(Seen::Text) => drop(found.text.insert(b.clone())),
            Some(Seen::Wide) => found.complete = false,
            Some(Seen::Binary) => {}
            None => {
                found.complete = false;
                break;
            }
        }
    }
    drop(out);
    drop(child);
    let _ = feed.join();
    found
}
