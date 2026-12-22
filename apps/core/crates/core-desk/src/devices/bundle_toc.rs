const MAX_VARIANTS: usize = 256;
const MAX_APKS: usize = 4096;
const MAX_VALUES: usize = 4096;
const ABI_NAMES: [&str; 9] = ["", "armeabi", "armeabi_v7a", "arm64_v8a", "x86", "x86_64", "mips", "mips64", "riscv64"];
const ASSET_TARGETING: [u64; 4] = [1, 3, 4, 5];
const DENSITY_NAMES: [&str; 9] = ["", "nodpi", "ldpi", "mdpi", "tvdpi", "hdpi", "xhdpi", "xxhdpi", "xxxhdpi"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TocApk {
    pub path: String,
    pub abis: Vec<String>,
    pub densities: Vec<String>,
    pub langs: Vec<String>,
    pub split_id: Option<String>,
    pub is_master: bool,
    pub standalone: bool,
    pub excluded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TocVariant {
    pub min_sdk: u32,
    pub apks: Vec<TocApk>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toc {
    pub package: Option<String>,
    pub variants: Vec<TocVariant>,
    pub assets: Vec<AssetSet>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetSet {
    pub name: String,
    pub install_time: bool,
    pub apks: Vec<TocApk>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TocError {
    Bad,
    Assets,
}

enum Val<'a> {
    Num(u64),
    Bytes(&'a [u8]),
    Skip,
}

type Fields<'a> = Vec<(u64, Val<'a>)>;

fn varint(b: &[u8], i: &mut usize) -> Option<u64> {
    let mut out = 0u64;
    for shift in (0..64).step_by(7) {
        let x = *b.get(*i)?;
        *i += 1;
        out |= u64::from(x & 0x7f) << shift;
        if x & 0x80 == 0 {
            return Some(out);
        }
    }
    None
}

fn fields(b: &[u8]) -> Option<Fields<'_>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let tag = varint(b, &mut i)?;
        let value = match tag & 7 {
            0 => Val::Num(varint(b, &mut i)?),
            1 | 5 => {
                i = i.checked_add(if tag & 7 == 1 { 8 } else { 4 }).filter(|n| *n <= b.len())?;
                Val::Skip
            }
            2 => {
                let len = usize::try_from(varint(b, &mut i)?).ok()?;
                let end = i.checked_add(len)?;
                let bytes = b.get(i..end)?;
                i = end;
                Val::Bytes(bytes)
            }
            _ => return None,
        };
        out.push((tag >> 3, value));
    }
    Some(out)
}

fn all<'a>(f: &Fields<'a>, num: u64) -> Vec<&'a [u8]> {
    f.iter()
        .filter_map(|(n, v)| match v {
            Val::Bytes(b) if *n == num => Some(*b),
            _ => None,
        })
        .collect()
}

fn first<'a>(f: &Fields<'a>, num: u64) -> Option<&'a [u8]> {
    all(f, num).into_iter().next()
}

fn number(f: &Fields<'_>, num: u64) -> Option<u64> {
    f.iter().find_map(|(n, v)| match v {
        Val::Num(x) if *n == num => Some(*x),
        _ => None,
    })
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn dig<'a>(b: &'a [u8], path: &[u64]) -> Option<&'a [u8]> {
    path.iter().try_fold(b, |b, n| first(&fields(b)?, *n))
}

fn aliases(targeting: &Fields<'_>, num: u64, names: &[&str]) -> Option<Vec<String>> {
    let Some(group) = first(targeting, num) else { return Some(Vec::new()) };
    let values = all(&fields(group)?, 1);
    if values.len() > MAX_VALUES {
        return None;
    }
    Some(values.into_iter().filter_map(|v| names.get(usize::try_from(number(&fields(v)?, 1)?).ok()?).filter(|n| !n.is_empty()).map(|n| n.to_string())).collect())
}

fn apk(desc: &[u8], variant_abis: &[String]) -> Option<TocApk> {
    let f = fields(desc)?;
    let path = text(first(&f, 2)?);
    let targeting = fields(first(&f, 1).unwrap_or(&[]))?;
    let mut abis = aliases(&targeting, 1, &ABI_NAMES)?;
    let densities = aliases(&targeting, 4, &DENSITY_NAMES)?;
    let langs = match first(&targeting, 3) {
        Some(l) => all(&fields(l)?, 1).into_iter().take(MAX_VALUES).map(text).collect(),
        None => Vec::new(),
    };
    let (split_id, is_master) = match first(&f, 3) {
        Some(s) => {
            let s = fields(s)?;
            (first(&s, 1).map(text), number(&s, 2).unwrap_or(0) != 0)
        }
        None => (None, false),
    };
    let standalone = first(&f, 4).is_some();
    let excluded = (5..=9).any(|n| first(&f, n).is_some());
    if standalone && abis.is_empty() {
        abis = variant_abis.to_vec();
    }
    Some(TocApk { path, abis, densities, langs, split_id, is_master, standalone, excluded })
}

fn install_time(meta: &[u8]) -> bool {
    let Some(f) = fields(meta) else { return true };
    match number(&f, 6).unwrap_or(0) {
        0 => number(&f, 2).unwrap_or(0) == 0,
        1 => true,
        _ => false,
    }
}

fn asset_apk(desc: &[u8]) -> Option<TocApk> {
    let f = fields(desc)?;
    let targeting = fields(first(&f, 1).unwrap_or(&[]))?;
    if targeting.iter().any(|(n, _)| !ASSET_TARGETING.contains(n)) {
        return None;
    }
    let slice = fields(first(&f, 7)?)?;
    let split_id = text(first(&slice, 1)?);
    if split_id.is_empty() {
        return None;
    }
    let mut out = apk(desc, &[])?;
    out.split_id = Some(split_id);
    out.is_master = number(&slice, 2).unwrap_or(0) != 0;
    Some(out)
}

fn asset_set(raw: &[u8]) -> Option<AssetSet> {
    let set = fields(raw)?;
    let meta = fields(first(&set, 1)?)?;
    let name: String = text(first(&meta, 1)?).chars().filter(|c| !c.is_control()).take(64).collect();
    if name.is_empty() {
        return None;
    }
    let install_time = match number(&meta, 4).unwrap_or(0) {
        1 => true,
        2 | 3 => false,
        0 if number(&meta, 2) == Some(1) => false,
        _ => return None,
    };
    let mut apks = Vec::new();
    if install_time {
        for desc in all(&set, 2) {
            apks.push(asset_apk(desc)?);
        }
        if apks.is_empty() || apks.len() > MAX_APKS {
            return None;
        }
    }
    Some(AssetSet { name, install_time, apks })
}

fn variants_of(root: &Fields<'_>) -> Option<Vec<TocVariant>> {
    let raw = all(root, 1);
    if raw.is_empty() || raw.len() > MAX_VARIANTS {
        return None;
    }
    let mut total = 0usize;
    let mut variants = Vec::new();
    for v in raw {
        let vf = fields(v)?;
        let targeting = first(&vf, 1).unwrap_or(&[]);
        let min_sdk = dig(targeting, &[1, 1, 1]).and_then(|m| number(&fields(m)?, 1)).and_then(|n| u32::try_from(n).ok()).unwrap_or(1);
        let abis = aliases(&fields(targeting)?, 2, &ABI_NAMES)?;
        let mut apks = Vec::new();
        for set in all(&vf, 2) {
            let sf = fields(set)?;
            if first(&sf, 1).is_some_and(|m| !install_time(m)) {
                continue;
            }
            let descs = all(&sf, 2);
            total += descs.len();
            if total > MAX_APKS {
                return None;
            }
            apks.extend(descs.into_iter().filter_map(|d| apk(d, &abis)));
        }
        variants.push(TocVariant { min_sdk, apks });
    }
    Some(variants)
}

pub fn parse_toc(b: &[u8]) -> Result<Toc, TocError> {
    let root = fields(b).ok_or(TocError::Bad)?;
    let variants = variants_of(&root).ok_or(TocError::Bad)?;
    let raw = all(&root, 3);
    if raw.len() > MAX_VARIANTS {
        return Err(TocError::Assets);
    }
    let assets = raw.into_iter().map(asset_set).collect::<Option<Vec<_>>>().ok_or(TocError::Assets)?;
    Ok(Toc { package: first(&root, 4).map(text), variants, assets })
}
