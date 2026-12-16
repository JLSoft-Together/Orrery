use crate::scope::Scope;
use crate::Span;

pub(crate) fn paint(caps: Vec<(usize, usize, usize, Scope)>) -> Vec<Span> {
    if caps.is_empty() {
        return Vec::new();
    }
    let mut cuts: Vec<usize> = Vec::with_capacity(caps.len() * 2);
    for (_, s, e, _) in &caps {
        cuts.push(*s);
        cuts.push(*e);
    }
    cuts.sort_unstable();
    cuts.dedup();
    let mut best: Vec<Option<(usize, usize, Scope)>> = vec![None; cuts.len() - 1];
    for (pat, s, e, scope) in caps {
        let width = e - s;
        let from = cuts.partition_point(|c| *c < s);
        let mut i = from;
        while i + 1 < cuts.len() && cuts[i] < e {
            let take = match best[i] {
                None => true,
                Some((p, w, _)) => width < w || (width == w && pat >= p),
            };
            if take {
                best[i] = Some((pat, width, scope));
            }
            i += 1;
        }
    }
    let mut out: Vec<Span> = Vec::new();
    for (i, b) in best.iter().enumerate() {
        let Some((_, _, scope)) = b else { continue };
        let (s, e) = (cuts[i], cuts[i + 1]);
        match out.last_mut() {
            Some(last) if last.end == s && last.scope == *scope => last.end = e,
            _ => out.push(Span { start: s, end: e, scope: *scope }),
        }
    }
    out
}
