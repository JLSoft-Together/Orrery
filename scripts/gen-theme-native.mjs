import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
export const SRC_JSON = path.join(ROOT, 'packages/mist-tokens/dist/themes.json')
export const SRC_NATIVE = path.join(ROOT, 'apps/core/crates/ui-base/src/theme/native-themes.json')
export const OUT_RUST = path.join(ROOT, 'apps/core/crates/ui-base/src/theme/generated.rs')
export const OUT_DTO = path.join(ROOT, 'apps/core/crates/ffi-swift/src/theme_dto.rs')
export const OUT_SWIFT = path.join(ROOT, 'apps/mac/Sources/OrreryUI/Theme/Tokens+Color.swift')

const HEX = /^#[0-9a-fA-F]{6}([0-9a-fA-F]{2})?$/

const snake = (k) => k.replace(/-/g, '_')
const upper = (k) => snake(k).toUpperCase()
const camel = (k) => snake(k).split('_').map((p, i) => (i === 0 ? p : p.charAt(0).toUpperCase() + p.slice(1))).join('')

function lit(s) {
  if (!/^[\x20-\x7e]*$/.test(s)) throw new Error(`non-ascii value: ${s}`)
  return JSON.stringify(s)
}

function rgba(v) {
  const h = v.slice(1).toLowerCase()
  return `Rgba(0x${h.length === 6 ? h + 'ff' : h})`
}

function setsOf(db) {
  const out = []
  for (const [id, t] of Object.entries(db.themes)) {
    if (t.kind === 'generated') continue
    for (const scheme of ['light', 'dark']) if (t[scheme]) out.push({ id, scheme, tokens: t[scheme] })
  }
  return out
}

function splitKeys(db) {
  const sets = setsOf(db)
  const first = sets[0].tokens
  const colors = []
  const strings = []
  for (const k of Object.keys(first)) {
    const allHex = sets.every((s) => typeof s.tokens[k] === 'string' && HEX.test(s.tokens[k]))
    ;(allHex ? colors : strings).push(k)
  }
  for (const s of sets) {
    const keys = Object.keys(s.tokens)
    if (keys.length !== colors.length + strings.length || keys.some((k) => !colors.includes(k) && !strings.includes(k))) {
      throw new Error(`token set mismatch ${s.id} ${s.scheme}`)
    }
  }
  return { sets, colors, strings }
}

function flatten(prefix, obj, out) {
  for (const [k, v] of Object.entries(obj)) {
    const name = `${prefix}_${upper(k)}`
    if (v && typeof v === 'object' && !Array.isArray(v)) flatten(name, v, out)
    else out.push([name, v])
  }
}

function frameConsts(frame) {
  const flat = []
  flatten('', frame, flat)
  return flat.map(([n, v]) => {
    const name = n.replace(/^_/, '')
    if (Array.isArray(v)) return `pub const ${name}: [f32; ${v.length}] = [${v.map((x) => (Number.isInteger(x) ? `${x}.0` : x)).join(', ')}];`
    return `pub const ${name}: ${v < 0 ? 'i16' : 'u16'} = ${v};`
  })
}

const SHAPE_FIELDS = [
  ['radius_window', 'RADIUS_WINDOW', ['radius', 'window']],
  ['radius_card', 'RADIUS_CARD', ['radius', 'card']],
  ['radius_control', 'RADIUS_CONTROL', ['radius', 'control']],
  ['radius_inner', 'RADIUS_INNER', ['radius', 'inner']],
  ['gap_shell', 'SPACE_GAP_SHELL', ['space', 'gap_shell']],
  ['pane_ring_w', 'SPACE_PANE_RING_W', ['space', 'pane_ring_w']],
  ['row', 'SIZE_ROW', ['density', 'row']],
  ['tab', 'SIZE_TAB', ['density', 'tab']],
  ['pane_head', 'SIZE_PANE_HEAD', ['density', 'pane_head']],
]

const CHROME_FIELDS = ['hairline', 'shadow_raised', 'shadow_floating', 'tint_hover', 'tint_selected', 'tint_accent']
const PANE_FIELDS = ['card_radius', 'border_w', 'seam_w', 'head_h', 'tab_h', 'tab_pad_x', 'tab_gap', 'tab_radius']

function shapeLit(theme) {
  const parts = SHAPE_FIELDS.map(([field, frameName, [group, key]]) => {
    const over = theme.shape?.[group]?.[key]
    return `${field}: ${Number.isInteger(over) ? over : `frame::${frameName}`}`
  })
  const label = theme.shape?.label
  const shadow = theme.shape?.edge?.card_shadow
  parts.push(`label_mono: ${label?.font === 'mono'}`)
  parts.push(`label_upper: ${label?.case === 'uppercase'}`)
  parts.push(`label_tracking_milli_em: ${Number.isInteger(label?.tracking_milli_em) ? label.tracking_milli_em : 0}`)
  parts.push(`card_shadow: ${typeof shadow === 'string' && shadow ? `Some(${lit(shadow)})` : 'None'}`)
  return `Shape { ${parts.join(', ')} }`
}

const LAYERS = ['menu', 'popover', 'dialog', 'palette', 'toast', 'floating', 'control', 'card']
const CORNERS = ['menu', 'palette', 'toast']

function layerLit(s) {
  return `LayerSpec { dy: ${s.dy}, blur: ${s.blur}, spread: ${s.spread}, color: ${rgba(s.color)}, inset: ${s.inset} }`
}

function nativeLits(db) {
  const L = []
  for (const [id, t] of Object.entries(db.themes)) {
    if (t.kind !== 'native') continue
    for (const scheme of t.schemes) {
      const extra = t.extra[scheme]
      for (const [k, v] of Object.entries(extra)) if (!HEX.test(v)) throw new Error(`${id} ${scheme} extra ${k}: ${v}`)
      L.push('    NativeDef {')
      L.push(`        theme: ${lit(id)},`)
      L.push(`        scheme: Scheme::${scheme === 'light' ? 'Light' : 'Dark'},`)
      L.push('        extra: Extra {')
      for (const [k, v] of Object.entries(extra)) L.push(`            ${snake(k)}: ${rgba(v)},`)
      L.push('        },')
      L.push('        shadows: Shadows {')
      for (const k of LAYERS) L.push(`            ${k}: &[${t.shadows[scheme][k].map(layerLit).join(', ')}],`)
      L.push('        },')
      L.push(`        corners: Corners { ${CORNERS.map((k) => `${k}: ${t.corners[k]}`).join(', ')} },`)
      L.push('    },')
    }
  }
  return L
}

export function genRust(db) {
  const { sets, colors, strings } = splitKeys(db)
  const L = []
  L.push('use super::elevation::LayerSpec;')
  L.push('use super::extra::{Corners, Extra, NativeDef, Shadows};')
  L.push('use super::rgba::Rgba;')
  L.push('use super::{Scheme, Tokens as TokenMap};')
  L.push('use std::borrow::Cow;')
  L.push('')
  L.push('pub mod frame {')
  for (const c of frameConsts(db.frame)) L.push(`    ${c}`)
  L.push('}')
  L.push('')
  L.push('#[derive(Clone, Copy, Debug, PartialEq, Eq)]')
  L.push('pub struct Shape {')
  for (const [f] of SHAPE_FIELDS) L.push(`    pub ${f}: u16,`)
  L.push('    pub label_mono: bool,')
  L.push('    pub label_upper: bool,')
  L.push('    pub label_tracking_milli_em: i16,')
  L.push("    pub card_shadow: Option<&'static str>,")
  L.push('}')
  L.push('')
  L.push(`pub const FRAME_SHAPE: Shape = ${shapeLit({})};`)
  L.push('')
  L.push('#[derive(Clone, Debug, PartialEq, Eq)]')
  L.push('pub struct Tokens {')
  for (const k of colors) L.push(`    pub ${snake(k)}: Rgba,`)
  for (const k of strings) L.push(`    pub ${snake(k)}: Cow<'static, str>,`)
  L.push('}')
  L.push('')
  L.push(`pub const COLOR_KEYS: [&str; ${colors.length}] = [${colors.map(lit).join(', ')}];`)
  L.push(`pub const STRING_KEYS: [&str; ${strings.length}] = [${strings.map(lit).join(', ')}];`)
  L.push('')
  L.push('fn col(m: &TokenMap, k: &str) -> Rgba {')
  L.push('    m.get(k).and_then(|v| Rgba::parse(v)).unwrap_or_default()')
  L.push('}')
  L.push('')
  L.push("fn text(m: &TokenMap, k: &str) -> Cow<'static, str> {")
  L.push('    Cow::Owned(m.get(k).cloned().unwrap_or_default())')
  L.push('}')
  L.push('')
  L.push('impl Tokens {')
  L.push('    pub fn from_map(m: &TokenMap) -> Tokens {')
  L.push('        Tokens {')
  for (const k of colors) L.push(`            ${snake(k)}: col(m, ${lit(k)}),`)
  for (const k of strings) L.push(`            ${snake(k)}: text(m, ${lit(k)}),`)
  L.push('        }')
  L.push('    }')
  L.push('')
  L.push('    pub fn color(&self, key: &str) -> Option<Rgba> {')
  L.push('        match key {')
  for (const k of colors) L.push(`            ${lit(k)} => Some(self.${snake(k)}),`)
  L.push('            _ => None,')
  L.push('        }')
  L.push('    }')
  L.push('')
  L.push('    pub fn string(&self, key: &str) -> Option<&str> {')
  L.push('        match key {')
  for (const k of strings) L.push(`            ${lit(k)} => Some(self.${snake(k)}.as_ref()),`)
  L.push('            _ => None,')
  L.push('        }')
  L.push('    }')
  L.push('}')
  L.push('')
  for (const s of sets) {
    L.push(`static ${upper(s.id)}_${s.scheme.toUpperCase()}: Tokens = Tokens {`)
    for (const k of colors) L.push(`    ${snake(k)}: ${rgba(s.tokens[k])},`)
    for (const k of strings) L.push(`    ${snake(k)}: Cow::Borrowed(${lit(s.tokens[k])}),`)
    L.push('};')
    L.push('')
  }
  L.push('#[derive(Clone, Copy, Debug, PartialEq, Eq)]')
  L.push('pub enum Kind {')
  L.push('    Palette,')
  L.push('    Legacy,')
  L.push('    Generated,')
  L.push('    Native,')
  L.push('}')
  L.push('')
  L.push('#[derive(Debug)]')
  L.push('pub struct ThemeDef {')
  L.push("    pub id: &'static str,")
  L.push('    pub kind: Kind,')
  L.push("    pub name: Option<&'static str>,")
  L.push("    pub name_key: Option<&'static str>,")
  L.push("    pub pair: Option<&'static str>,")
  L.push('    pub stars: bool,')
  L.push('    pub is_default: bool,')
  L.push("    pub schemes: &'static [Scheme],")
  L.push("    pub light: Option<&'static Tokens>,")
  L.push("    pub dark: Option<&'static Tokens>,")
  L.push('    pub shape: Shape,')
  L.push('}')
  L.push('')
  L.push('#[derive(Clone, Copy, Debug, PartialEq, Eq)]')
  L.push('pub struct Variant {')
  L.push("    pub key: &'static str,")
  L.push("    pub theme: &'static str,")
  L.push('    pub scheme: Scheme,')
  L.push('}')
  L.push('')
  const opt = (v) => (v == null ? 'None' : `Some(${lit(v)})`)
  const ids = Object.keys(db.themes)
  L.push(`pub static THEMES: [ThemeDef; ${ids.length}] = [`)
  const variants = []
  for (const id of ids) {
    const t = db.themes[id]
    const kind = { palette: 'Palette', legacy: 'Legacy', native: 'Native' }[t.kind] ?? 'Generated'
    const schemes = t.schemes.map((s) => `Scheme::${s === 'light' ? 'Light' : 'Dark'}`).join(', ')
    const ref = (sc) => (t[sc] && t.kind !== 'generated' ? `Some(&${upper(id)}_${sc.toUpperCase()})` : 'None')
    L.push('    ThemeDef {')
    L.push(`        id: ${lit(id)},`)
    L.push(`        kind: Kind::${kind},`)
    L.push(`        name: ${opt(t.name)},`)
    L.push(`        name_key: ${opt(t.name_key)},`)
    L.push(`        pair: ${opt(t.pair)},`)
    L.push(`        stars: ${t.stars === true},`)
    L.push(`        is_default: ${t.default === true},`)
    L.push(`        schemes: &[${schemes}],`)
    L.push(`        light: ${ref('light')},`)
    L.push(`        dark: ${ref('dark')},`)
    L.push(`        shape: ${shapeLit(t)},`)
    L.push('    },')
    for (const s of t.schemes) variants.push({ key: t.schemes.length === 2 ? `${id}-${s}` : id, theme: id, scheme: s })
  }
  L.push('];')
  L.push('')
  L.push(`pub static VARIANTS: [Variant; ${variants.length}] = [`)
  for (const v of variants) L.push(`    Variant { key: ${lit(v.key)}, theme: ${lit(v.theme)}, scheme: Scheme::${v.scheme === 'light' ? 'Light' : 'Dark'} },`)
  L.push('];')
  L.push('')
  const natives = nativeLits(db)
  L.push(`pub static NATIVE: [NativeDef; ${natives.filter((l) => l === '    NativeDef {').length}] = [`)
  L.push(...natives)
  L.push('];')
  L.push('')
  const aliases = Object.entries(db.aliases)
  L.push(`pub static ALIASES: [(&str, &str); ${aliases.length}] = [${aliases.map(([a, b]) => `(${lit(a)}, ${lit(b)})`).join(', ')}];`)
  L.push('')
  L.push("pub fn canonical(id: &str) -> &str {")
  L.push('    ALIASES.iter().find(|(a, _)| *a == id).map_or(id, |(_, b)| *b)')
  L.push('}')
  L.push('')
  L.push("pub fn theme(id: &str) -> Option<&'static ThemeDef> {")
  L.push('    let id = canonical(id);')
  L.push('    THEMES.iter().find(|t| t.id == id)')
  L.push('}')
  L.push('')
  L.push("pub fn tokens(id: &str, scheme: Scheme) -> Option<&'static Tokens> {")
  L.push('    let t = theme(id)?;')
  L.push('    let (want, other) = if scheme.is_light() { (t.light, t.dark) } else { (t.dark, t.light) };')
  L.push('    want.or(other)')
  L.push('}')
  L.push('')
  L.push("pub fn shape(id: &str) -> &'static Shape {")
  L.push('    theme(id).map_or(&FRAME_SHAPE, |t| &t.shape)')
  L.push('}')
  L.push('')
  L.push("pub fn variant(key: &str) -> Option<&'static Variant> {")
  L.push('    VARIANTS.iter().find(|v| v.key == key)')
  L.push('}')
  L.push('')
  return L.join('\n')
}

export function genDto(db) {
  const { colors, strings } = splitKeys(db)
  const L = []
  L.push('use ui_base::theme::elevation::Chrome;')
  L.push('use ui_base::theme::generated::{Shape, Tokens};')
  L.push('use ui_base::theme::pane::PaneChrome;')
  L.push('')
  L.push('#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]')
  L.push('pub struct ShapeDto {')
  for (const [f] of SHAPE_FIELDS) L.push(`    pub ${f}: u16,`)
  L.push('    pub label_mono: bool,')
  L.push('    pub label_upper: bool,')
  L.push('    pub label_tracking_milli_em: i16,')
  L.push('    pub card_shadow: Option<String>,')
  L.push('}')
  L.push('')
  L.push('impl From<&Shape> for ShapeDto {')
  L.push('    fn from(s: &Shape) -> ShapeDto {')
  L.push('        ShapeDto {')
  for (const [f] of SHAPE_FIELDS) L.push(`            ${f}: s.${f},`)
  L.push('            label_mono: s.label_mono,')
  L.push('            label_upper: s.label_upper,')
  L.push('            label_tracking_milli_em: s.label_tracking_milli_em,')
  L.push('            card_shadow: s.card_shadow.map(str::to_string),')
  L.push('        }')
  L.push('    }')
  L.push('}')
  L.push('')
  L.push('#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]')
  L.push('pub struct ChromeDto {')
  for (const f of CHROME_FIELDS) L.push(`    pub ${f}: u32,`)
  L.push('}')
  L.push('')
  L.push('impl From<&Chrome> for ChromeDto {')
  L.push('    fn from(c: &Chrome) -> ChromeDto {')
  L.push('        ChromeDto {')
  for (const f of CHROME_FIELDS) L.push(`            ${f}: c.${f}.0,`)
  L.push('        }')
  L.push('    }')
  L.push('}')
  L.push('')
  L.push('#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]')
  L.push('pub struct PaneDto {')
  for (const f of PANE_FIELDS) L.push(`    pub ${f}: u16,`)
  L.push('}')
  L.push('')
  L.push('impl From<&PaneChrome> for PaneDto {')
  L.push('    fn from(p: &PaneChrome) -> PaneDto {')
  L.push('        PaneDto {')
  for (const f of PANE_FIELDS) L.push(`            ${f}: p.${f},`)
  L.push('        }')
  L.push('    }')
  L.push('}')
  L.push('')
  L.push('#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]')
  L.push('pub struct TokensDto {')
  for (const k of colors) L.push(`    pub ${snake(k)}: u32,`)
  for (const k of strings) L.push(`    pub ${snake(k)}: String,`)
  L.push('}')
  L.push('')
  L.push('impl From<&Tokens> for TokensDto {')
  L.push('    fn from(t: &Tokens) -> TokensDto {')
  L.push('        TokensDto {')
  for (const k of colors) L.push(`            ${snake(k)}: t.${snake(k)}.0,`)
  for (const k of strings) L.push(`            ${snake(k)}: t.${snake(k)}.to_string(),`)
  L.push('        }')
  L.push('    }')
  L.push('}')
  L.push('')
  return L.join('\n')
}

export function genSwift(db) {
  const { colors } = splitKeys(db)
  const L = []
  L.push('import SwiftUI')
  L.push('import OrreryBridge')
  L.push('')
  L.push('extension TokensDto {')
  for (const k of colors) L.push(`    public var ${camel(k)}Color: Color { RGBA(rgba8: ${camel(k)}).color }`)
  L.push('')
  L.push('    public func rgba(_ key: String) -> RGBA? {')
  L.push('        switch key {')
  for (const k of colors) L.push(`        case ${lit(k)}: RGBA(rgba8: ${camel(k)})`)
  L.push('        default: nil')
  L.push('        }')
  L.push('    }')
  L.push('}')
  L.push('')
  return L.join('\n')
}

export function loadDb() {
  const db = JSON.parse(fs.readFileSync(SRC_JSON, 'utf8'))
  const native = JSON.parse(fs.readFileSync(SRC_NATIVE, 'utf8'))
  for (const id of Object.keys(native.themes)) if (db.themes[id] || db.aliases[id]) throw new Error(`native theme ${id} already exists`)
  return { ...db, themes: { ...db.themes, ...native.themes } }
}

export function outputs() {
  const db = loadDb()
  return [
    [OUT_RUST, genRust(db)],
    [OUT_DTO, genDto(db)],
    [OUT_SWIFT, genSwift(db)],
  ]
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const check = process.argv.includes('--check')
  let stale = 0
  for (const [file, text] of outputs()) {
    const cur = fs.existsSync(file) ? fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n') : null
    if (cur === text) continue
    if (check) {
      stale++
      console.error(`stale: ${path.relative(ROOT, file)}`)
    } else {
      fs.writeFileSync(file, text)
      console.log(`wrote ${path.relative(ROOT, file)}`)
    }
  }
  if (check && stale) process.exit(1)
  if (check) console.log('ok')
}
