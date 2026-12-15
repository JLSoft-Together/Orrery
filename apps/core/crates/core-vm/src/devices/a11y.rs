use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::inspect::{bounds_text, has_area, id_name, sanitize, short_class, DevUiNode};
use crate::derive::header::js_round;
use crate::js::{js_num, js_trim};

pub const MIN_TARGET_DP: f64 = 48.0;
pub const CONTRAST_NORMAL: f64 = 4.5;
pub const CONTRAST_LARGE: f64 = 3.0;
pub const FINDINGS_MAX: usize = 200;
pub const PROMPT_MAX: usize = 6000;
const SAMPLES_MAX: f64 = 4096.0;
const CONTROL_CLASS: [&str; 9] = ["Image", "Button", "CheckBox", "Switch", "Radio", "Toggle", "Chip", "SeekBar", "Spinner"];
const KIND_ORDER: [A11yKind; 4] = [A11yKind::NoLabel, A11yKind::SmallTarget, A11yKind::LowContrast, A11yKind::DupLabel];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum A11yKind {
    NoLabel,
    SmallTarget,
    LowContrast,
    DupLabel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct A11yFinding {
    pub kind: A11yKind,
    pub node: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w_dp: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub h_dp: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ratio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

impl A11yFinding {
    fn new(kind: A11yKind, node: usize) -> A11yFinding {
        A11yFinding { kind, node: node as f64, w_dp: None, h_dp: None, ratio: None, fg: None, bg: None, label: None }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Pixels {
    pub width: f64,
    pub height: f64,
    pub data: Vec<f64>,
}

impl Pixels {
    fn at(&self, i: usize) -> f64 {
        self.data.get(i).copied().unwrap_or(0.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ContrastState {
    Done,
    NoImage,
    Black,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct A11yReport {
    pub findings: Vec<A11yFinding>,
    pub density: Option<f64>,
    pub contrast: ContrastState,
    pub truncated: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Screen {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct A11yInput {
    pub density: Option<f64>,
    pub screen: Screen,
    pub pixels: Option<Pixels>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct A11yCounts {
    #[serde(rename = "no-label")]
    pub no_label: usize,
    #[serde(rename = "small-target")]
    pub small_target: usize,
    #[serde(rename = "low-contrast")]
    pub low_contrast: usize,
    #[serde(rename = "dup-label")]
    pub dup_label: usize,
}

type Rgb = [f64; 3];

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ContrastEstimate {
    pub ratio: f64,
    pub fg: Rgb,
    pub bg: Rgb,
}

fn own(n: &DevUiNode) -> bool {
    !js_trim(&n.text).is_empty() || !js_trim(&n.desc).is_empty()
}

fn is_control(n: &DevUiNode) -> bool {
    let class = short_class(&n.cls);
    n.clickable || (n.focusable == Some(true) && CONTROL_CLASS.iter().any(|c| class.contains(c)))
}

fn linear(c: f64) -> f64 {
    let s = c / 255.0;
    if s <= 0.03928 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

pub fn luminance(r: f64, g: f64, b: f64) -> f64 {
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let la = luminance(a[0], a[1], a[2]);
    let lb = luminance(b[0], b[1], b[2]);
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

fn hex(c: Rgb) -> String {
    format!("#{}", c.iter().map(|v| format!("{:02x}", js_round(*v) as i64)).collect::<String>())
}

pub fn is_black(px: &Pixels) -> bool {
    let total = px.width * px.height;
    if total == 0.0 || total.is_nan() {
        return true;
    }
    let step = ((total / SAMPLES_MAX).floor() as usize).max(1);
    let (mut dark, mut n) = (0usize, 0usize);
    let mut i = 0usize;
    while (i as f64) < total {
        let o = i * 4;
        if px.at(o).max(px.at(o + 1)).max(px.at(o + 2)) < 10.0 {
            dark += 1;
        }
        n += 1;
        i += step;
    }
    dark as f64 / n as f64 >= 0.98
}

struct Bin {
    n: f64,
    r: f64,
    g: f64,
    b: f64,
}

fn avg(v: &Bin) -> Rgb {
    [v.r / v.n, v.g / v.n, v.b / v.n]
}

pub fn estimate_contrast(px: &Pixels, b: [f64; 4]) -> Option<ContrastEstimate> {
    let x0 = (b[0].floor() + 1.0).max(0.0);
    let y0 = (b[1].floor() + 1.0).max(0.0);
    let x1 = px.width.min(b[2].ceil() - 1.0);
    let y1 = px.height.min(b[3].ceil() - 1.0);
    let (w, h) = (x1 - x0, y1 - y0);
    if w < 2.0 || h < 2.0 {
        return None;
    }
    let step = ((w * h / SAMPLES_MAX).sqrt().ceil() as usize).max(1);
    let mut index: HashMap<i64, usize> = HashMap::new();
    let mut bins: Vec<Bin> = Vec::new();
    let mut total = 0.0;
    let mut y = y0 as usize;
    while (y as f64) < y1 {
        let mut x = x0 as usize;
        while (x as f64) < x1 {
            let o = (y * px.width as usize + x) * 4;
            let (r, g, bl) = (px.at(o), px.at(o + 1), px.at(o + 2));
            let key = (((r as i64) >> 4) << 8) | (((g as i64) >> 4) << 4) | ((bl as i64) >> 4);
            let slot = *index.entry(key).or_insert_with(|| {
                bins.push(Bin { n: 0.0, r: 0.0, g: 0.0, b: 0.0 });
                bins.len() - 1
            });
            let bin = &mut bins[slot];
            bin.n += 1.0;
            bin.r += r;
            bin.g += g;
            bin.b += bl;
            total += 1.0;
            x += step;
        }
        y += step;
    }
    let mut sorted: Vec<&Bin> = bins.iter().collect();
    sorted.sort_by(|a, b| b.n.partial_cmp(&a.n).unwrap_or(std::cmp::Ordering::Equal));
    let bg = avg(sorted.first()?);
    let others: Vec<&Bin> = sorted[1..].iter().copied().filter(|v| contrast_ratio(avg(v), bg) >= 1.25).collect();
    let ink: f64 = others.iter().map(|v| v.n).sum();
    if others.is_empty() || ink / total < 0.03 {
        return None;
    }
    let floor = others[0].n / 4.0;
    let mut fg = avg(others[0]);
    let mut best = contrast_ratio(fg, bg);
    for v in &others {
        if v.n < floor {
            continue;
        }
        let c = avg(v);
        let r = contrast_ratio(c, bg);
        if r > best {
            best = r;
            fg = c;
        }
    }
    Some(ContrastEstimate { ratio: js_round(best * 100.0) / 100.0, fg, bg })
}

pub fn a11y_check(nodes: &[DevUiNode], input: &A11yInput) -> A11yReport {
    let screen = input.screen;
    let pixels = input.pixels.as_ref();
    let density = input.density.filter(|d| *d > 0.0);
    let on_screen = |n: &DevUiNode| has_area(n) && n.bounds[2] > 0.0 && n.bounds[3] > 0.0 && n.bounds[0] < screen.width && n.bounds[1] < screen.height && n.pkg != "com.android.systemui";
    let mut labelled: Vec<bool> = nodes.iter().map(own).collect();
    for i in (0..nodes.len()).rev() {
        let p = nodes[i].parent;
        if labelled[i] && p >= 0.0 && p < i as f64 {
            labelled[p as usize] = true;
        }
    }
    let contrast = match pixels {
        None => ContrastState::NoImage,
        Some(p) if is_black(p) => ContrastState::Black,
        Some(_) => ContrastState::Done,
    };
    let sx = pixels.map_or(1.0, |p| p.width / screen.width.max(1.0));
    let sy = pixels.map_or(1.0, |p| p.height / screen.height.max(1.0));
    let mut out: Vec<A11yFinding> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for (i, n) in nodes.iter().enumerate() {
        if !on_screen(n) {
            continue;
        }
        let control = is_control(n);
        if control && !labelled[i] {
            out.push(A11yFinding::new(A11yKind::NoLabel, i));
        }
        if let (true, Some(d)) = (control, density) {
            let dp = d / 160.0;
            let w = js_round((n.bounds[2] - n.bounds[0]) / dp);
            let h = js_round((n.bounds[3] - n.bounds[1]) / dp);
            if w < MIN_TARGET_DP || h < MIN_TARGET_DP {
                out.push(A11yFinding { w_dp: Some(w), h_dp: Some(h), ..A11yFinding::new(A11yKind::SmallTarget, i) });
            }
        }
        if let (ContrastState::Done, Some(px)) = (contrast, pixels) {
            if !js_trim(&n.text).is_empty() {
                let b = [n.bounds[0] * sx, n.bounds[1] * sy, n.bounds[2] * sx, n.bounds[3] * sy];
                if let Some(est) = estimate_contrast(px, b).filter(|e| e.ratio < CONTRAST_NORMAL) {
                    out.push(A11yFinding { ratio: Some(est.ratio), fg: Some(hex(est.fg)), bg: Some(hex(est.bg)), ..A11yFinding::new(A11yKind::LowContrast, i) });
                }
            }
        }
        let desc = js_trim(&n.desc).to_lowercase();
        if control && !desc.is_empty() {
            let key = format!("{}\u{0}{desc}", js_num(n.parent));
            if !seen.insert(key) {
                out.push(A11yFinding { label: Some(js_trim(&n.desc).to_string()), ..A11yFinding::new(A11yKind::DupLabel, i) });
            }
        }
    }
    let order = |k: A11yKind| KIND_ORDER.iter().position(|o| *o == k).unwrap_or(0);
    out.sort_by(|a, b| a.node.partial_cmp(&b.node).unwrap_or(std::cmp::Ordering::Equal).then(order(a.kind).cmp(&order(b.kind))));
    let truncated = out.len() > FINDINGS_MAX;
    out.truncate(FINDINGS_MAX);
    A11yReport { findings: out, density, contrast, truncated }
}

pub fn a11y_counts(findings: &[A11yFinding]) -> A11yCounts {
    let count = |k: A11yKind| findings.iter().filter(|f| f.kind == k).count();
    A11yCounts { no_label: count(A11yKind::NoLabel), small_target: count(A11yKind::SmallTarget), low_contrast: count(A11yKind::LowContrast), dup_label: count(A11yKind::DupLabel) }
}

pub fn node_ref(n: &DevUiNode) -> String {
    if !n.res_id.is_empty() {
        let name = id_name(&n.res_id);
        let name = name.strip_prefix("android:id/").map_or(name.clone(), |r| format!("android:{r}"));
        return format!("@id/{name}");
    }
    let text = sanitize(if n.text.is_empty() { &n.desc } else { &n.text }, 60);
    if !text.is_empty() {
        return format!("\"{text}\"");
    }
    let cls = short_class(&n.cls);
    format!("{} {}", if cls.is_empty() { "view" } else { cls }, bounds_text(&n.bounds))
}

fn problem(f: &A11yFinding) -> String {
    let num = |v: Option<f64>| v.map_or("undefined".to_string(), js_num);
    let s = |v: &Option<String>| v.clone().unwrap_or_else(|| "undefined".into());
    match f.kind {
        A11yKind::NoLabel => "no text or contentDescription for screen readers".into(),
        A11yKind::SmallTarget => format!("touch target {}\u{d7}{} dp, needs {m}\u{d7}{m} dp", num(f.w_dp), num(f.h_dp), m = js_num(MIN_TARGET_DP)),
        A11yKind::LowContrast => format!(
            "text contrast about {}:1 ({} on {}, estimated from the screenshot), needs {}:1 ({}:1 for large text)",
            num(f.ratio),
            s(&f.fg),
            s(&f.bg),
            js_num(CONTRAST_NORMAL),
            js_num(CONTRAST_LARGE)
        ),
        A11yKind::DupLabel => format!("same contentDescription as a sibling: \"{}\"", sanitize(f.label.as_deref().unwrap_or(""), 60)),
    }
}

fn utf16(s: &str) -> usize {
    s.encode_utf16().count()
}

pub fn a11y_prompt(nodes: &[DevUiNode], findings: &[A11yFinding], device: &str, hits: &BTreeMap<String, Vec<String>>) -> String {
    let head = format!("Fix these accessibility problems found on {} (Orrery check of the view tree and screenshot):", sanitize(device, 80));
    let mut lines: Vec<String> = Vec::new();
    let mut size = utf16(&head);
    let mut i = 0;
    while i < findings.len() {
        let f = &findings[i];
        let Some(n) = nodes.get(f.node as usize) else {
            i += 1;
            continue;
        };
        let files = hits.get(&js_num(f.node)).map_or(&[][..], Vec::as_slice);
        let cls = short_class(&n.cls);
        let tail = if files.is_empty() { String::new() } else { format!(", {}", files.iter().map(|p| format!("@{p}")).collect::<Vec<_>>().join(", ")) };
        let line = format!("- {} ({}), {}{tail}", node_ref(n), if cls.is_empty() { "view" } else { cls }, problem(f));
        if size + utf16(&line) + 1 > PROMPT_MAX - 40 {
            break;
        }
        size += utf16(&line) + 1;
        lines.push(line);
        i += 1;
    }
    if i < findings.len() {
        lines.push(format!("\u{2026} {} more", findings.len() - i));
    }
    let mut all = vec![head];
    all.extend(lines);
    all.join("\n")
}
