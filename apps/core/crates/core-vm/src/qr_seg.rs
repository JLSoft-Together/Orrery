#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Numeric,
    Alnum,
    Byte,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seg {
    pub mode: Mode,
    pub data: Vec<u8>,
    pub len: usize,
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

fn is_alnum_sym(c: char) -> bool {
    c.is_ascii_uppercase() || matches!(c, ' ' | '$' | '%' | '*' | '+' | '-' | '.' | '/' | ':')
}

fn class(c: char) -> Mode {
    if is_digit(c) {
        Mode::Numeric
    } else if is_alnum_sym(c) {
        Mode::Alnum
    } else {
        Mode::Byte
    }
}

pub fn raw_split(text: &str) -> Vec<(Mode, String, usize)> {
    let mut out: Vec<(Mode, String, usize)> = Vec::new();
    for c in text.chars() {
        let m = class(c);
        match out.last_mut() {
            Some((lm, s, n)) if *lm == m => {
                s.push(c);
                *n += c.len_utf16();
            }
            _ => out.push((m, c.to_string(), c.len_utf16())),
        }
    }
    out
}

pub fn char_count_bits(mode: Mode, version: usize) -> usize {
    let t = match mode {
        Mode::Numeric => [10, 12, 14],
        Mode::Alnum => [9, 11, 13],
        Mode::Byte => [8, 16, 16],
    };
    if version < 10 {
        t[0]
    } else if version < 27 {
        t[1]
    } else {
        t[2]
    }
}

pub fn bits_length(len: usize, mode: Mode) -> usize {
    match mode {
        Mode::Numeric => 10 * (len / 3) + if !len.is_multiple_of(3) { (len % 3) * 3 + 1 } else { 0 },
        Mode::Alnum => 11 * (len / 2) + 6 * (len % 2),
        Mode::Byte => 8 * len,
    }
}

struct Node {
    mode: Mode,
    data: String,
    len: usize,
    last: usize,
}

fn nodes_of(raw: &[(Mode, String, usize)]) -> Vec<Vec<Node>> {
    let mk = |mode, d: &str, len| Node { mode, data: d.to_string(), len, last: 0 };
    raw.iter()
        .map(|(m, d, n)| match m {
            Mode::Numeric => vec![mk(Mode::Numeric, d, *n), mk(Mode::Alnum, d, *n), mk(Mode::Byte, d, *n)],
            Mode::Alnum => vec![mk(Mode::Alnum, d, *n), mk(Mode::Byte, d, *n)],
            Mode::Byte => vec![mk(Mode::Byte, d, d.len())],
        })
        .collect()
}

fn shortest(adj: &[Vec<(usize, i64)>], from: usize, to: usize) -> Vec<usize> {
    let mut cost: Vec<Option<i64>> = vec![None; adj.len()];
    let mut pred = vec![usize::MAX; adj.len()];
    let mut open: Vec<(usize, i64)> = vec![(from, 0)];
    cost[from] = Some(0);
    while !open.is_empty() {
        let (u, cu) = open.remove(0);
        for &(v, w) in &adj[u] {
            let total = cu + w;
            if cost[v].is_none_or(|c| c > total) {
                cost[v] = Some(total);
                open.push((v, total));
                open.sort_by_key(|x| x.1);
                pred[v] = u;
            }
        }
    }
    let mut path = vec![to];
    let mut at = to;
    while at != from && pred[at] != usize::MAX {
        at = pred[at];
        path.push(at);
    }
    path.reverse();
    path
}

const START: usize = 0;
const END: usize = 1;

pub fn optimize(raw: &[(Mode, String, usize)], version: usize) -> Vec<Seg> {
    let blank = || Node { mode: Mode::Byte, data: String::new(), len: 0, last: 0 };
    let mut nodes = vec![blank(), blank()];
    let mut group_ids: Vec<Vec<usize>> = Vec::new();
    for g in nodes_of(raw) {
        let base = nodes.len();
        group_ids.push((0..g.len()).map(|j| base + j).collect());
        nodes.extend(g);
    }
    let mut adj: Vec<Vec<(usize, i64)>> = vec![Vec::new(); nodes.len()];
    let mut prev = vec![START];
    for ids in &group_ids {
        for &key in ids {
            let (mode, len) = (nodes[key].mode, nodes[key].len);
            for &p in &prev {
                if p != START && nodes[p].mode == mode {
                    let last = nodes[p].last;
                    adj[p].push((key, bits_length(last + len, mode) as i64 - bits_length(last, mode) as i64));
                    nodes[p].last += len;
                } else {
                    if p != START {
                        nodes[p].last = len;
                    }
                    adj[p].push((key, (bits_length(len, mode) + 4 + char_count_bits(mode, version)) as i64));
                }
            }
        }
        prev = ids.clone();
    }
    for p in prev {
        adj[p].push((END, 0));
    }
    let path = shortest(&adj, START, END);
    let mut merged: Vec<(Mode, String)> = Vec::new();
    for &id in path.iter().filter(|id| **id != START && **id != END) {
        let n = &nodes[id];
        match merged.last_mut() {
            Some((m, d)) if *m == n.mode => d.push_str(&n.data),
            _ => merged.push((n.mode, n.data.clone())),
        }
    }
    merged
        .into_iter()
        .map(|(mode, d)| {
            let data = d.into_bytes();
            Seg { mode, len: data.len(), data }
        })
        .collect()
}

const DATA_CODEWORDS_M: [usize; 40] = [
    16, 28, 44, 64, 86, 108, 124, 154, 182, 216, 254, 290, 334, 365, 415, 453, 507, 563, 627, 669, 714, 782, 860, 914, 1000, 1062, 1128, 1193, 1267, 1373, 1455, 1541, 1631, 1725, 1812, 1914, 1992, 2102, 2216,
    2334,
];

pub fn capacity_bits(version: usize) -> usize {
    DATA_CODEWORDS_M[version - 1] * 8
}

pub fn best_version(segs: &[(Mode, usize)]) -> Option<usize> {
    (1..=40).find(|&v| {
        let total: usize = segs.iter().map(|(m, n)| char_count_bits(*m, v) + 4 + bits_length(*n, *m)).sum();
        total <= capacity_bits(v)
    })
}

pub fn estimate_version(raw: &[(Mode, String, usize)]) -> Option<usize> {
    if raw.len() == 1 {
        let (m, d, n) = &raw[0];
        let len = if *m == Mode::Byte { d.len() } else { *n };
        return (1..=40).find(|&v| {
            let usable = capacity_bits(v) - char_count_bits(*m, v) - 4;
            let cap = match m {
                Mode::Numeric => usable * 3 / 10,
                Mode::Alnum => usable * 2 / 11,
                Mode::Byte => usable / 8,
            };
            len <= cap
        });
    }
    let segs: Vec<(Mode, usize)> = raw.iter().map(|(m, d, n)| (*m, if *m == Mode::Byte { d.len() } else { *n })).collect();
    best_version(&segs)
}
