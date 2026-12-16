import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { lighten, parseColor, splitTop, toHex } from './lib/css-color.mjs'
import { cascade, makeResolver, parseCss, parseDecls, readBlock, stripComments } from './lib/css-engine.mjs'
import { buildSchema } from './lib/token-schema.mjs'
import { FRAME_CHROME, buildChrome } from './lib/token-chrome.mjs'
import { ACCENT_HI_FACTOR, ALIASES, FRAME_SPEC, KEYS, LEGACY_OVERRIDES, kindOf } from './lib/token-keys.mjs'

export const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
export const OUT_JSON = path.join(ROOT, 'packages/mist-tokens/dist/themes.json')
export const OUT_SCHEMA = path.join(path.dirname(OUT_JSON), 'themes.schema.json')

export const CSS_FILES = [
  'apps/web/src/style.css',
  'apps/web/src/themes.css',
  'packages/mist-tokens/tokens.css',
  'apps/web/src/features/next/tokens.css',
  'packages/mist-tokens/palettes.css',
]

const APPLE_IDS = ['light', 'dark']
const GENERATED_IDS = ['random', 'custom']

export function loadSources(root = ROOT) {
  const texts = CSS_FILES.map((f) => fs.readFileSync(path.join(root, f), 'utf8'))
  return { texts, rules: texts.flatMap((t, i) => parseCss(t, false, CSS_FILES[i])) }
}

function nextCtx(theme, dark) {
  const attrs = { 'data-ui': 'next', 'data-glass': 'reduced' }
  if (theme) attrs['data-next-theme'] = theme
  return { attrs, classes: dark ? ['dark'] : [] }
}

function classicCtx(id, dark) {
  return { attrs: APPLE_IDS.includes(id) ? {} : { 'data-theme': id }, classes: dark ? ['dark'] : [] }
}

function readScheme(lookup, missing, label) {
  const out = {}
  for (const key of KEYS) {
    const v = lookup(`--ccm-${key}`)
    if (v === undefined || v === '') missing.push(`${label}.${key}`)
    else out[key] = v
  }
  return out
}

export function paletteScheme(rules, id, dark, missing) {
  const vars = cascade(rules, nextCtx(id, dark))
  return readScheme(makeResolver(vars), missing, `${id}.${dark ? 'dark' : 'light'}`)
}

export function legacyVars(rules, id, dark) {
  return cascade(rules, classicCtx(id, dark))
}

export function legacyScheme(rules, id, dark, missing) {
  const vars = legacyVars(rules, id, dark)
  const defaults = cascade(rules, nextCtx(null, dark))
  const merged = new Map(vars)
  for (const key of KEYS) {
    const name = `--ccm-${key}`
    if (!merged.has(name) && defaults.has(name)) merged.set(name, defaults.get(name))
  }
  for (const [key, expr] of Object.entries(LEGACY_OVERRIDES)) {
    if (key === 'well-dim' && vars.has('--ccm-well-dim')) continue
    merged.set(`--ccm-${key}`, expr)
  }
  const lookup = makeResolver(merged)
  const label = `${id}.${dark ? 'dark' : 'light'}`
  const out = readScheme(lookup, missing, label)
  const accent = parseColor(out.accent ?? '')
  if (accent) out['accent-hi'] = toHex(lighten(accent, ACCENT_HI_FACTOR))
  return out
}

function emOf(v) {
  const t = v.trim()
  if (t === 'normal') return 0
  const m = /^(-?[\d.]+)em$/.exec(t)
  return m ? Math.round(parseFloat(m[1]) * 1000) : undefined
}

export function legacyShape(rules, theme, id, dark, frame, missing) {
  const label = `${id}.shape`
  const vars = legacyVars(rules, id, dark)
  const lookup = makeResolver(vars)
  const num = (name, fallback) => {
    const raw = lookup(name) ?? theme.get(name)
    const v = raw === undefined || raw === '' ? undefined : px(raw)
    if (v !== undefined) return v
    if (fallback === undefined) missing.push(`${label}.${name}`)
    return fallback
  }
  const card = num('--radius-card')
  const radius = { window: num('--radius-window', card), card, control: num('--radius-control'), inner: num('--radius-inner') }
  const space = { gap_shell: num('--ccm-gap-shell'), pane_ring_w: num('--ccm-pane-ring-w', frame.space.pane_ring_w) }
  const density = { row: frame.size.row, tab: frame.size.tab, pane_head: frame.size.pane_head }
  const fontDecl = vars.get('--ccm-label-font') ?? ''
  const fontRaw = fontDecl.replace(/var\((--[\w-]+)\)/g, (_, n) => theme.get(n) ?? vars.get(n) ?? n)
  const caseRaw = (lookup('--ccm-label-case') ?? '').trim()
  const tracking = emOf(lookup('--ccm-label-tracking') ?? '')
  if (!['none', 'uppercase'].includes(caseRaw)) missing.push(`${label}.label-case`)
  if (tracking === undefined) missing.push(`${label}.label-tracking`)
  const shadow = lookup('--ccm-card-shadow')
  if (!shadow) missing.push(`${label}.card-shadow`)
  return {
    radius,
    space,
    density,
    edge: { card_shadow: shadow ?? '' },
    label: { font: /monospace|mono/i.test(fontRaw) ? 'mono' : 'sans', case: caseRaw, tracking_milli_em: tracking ?? 0 },
  }
}

export function legacyDirectKeys(rules, id, dark) {
  const vars = legacyVars(rules, id, dark)
  return KEYS.filter((k) => vars.has(`--ccm-${k}`) && !(k in LEGACY_OVERRIDES) && k !== 'accent-hi')
}

function px(v) {
  const m = /^(-?[\d.]+)(px|rem)?$/.exec(v.trim())
  if (!m) return undefined
  return m[2] === 'rem' ? parseFloat(m[1]) * 16 : parseFloat(m[1])
}

function ms(v) {
  const m = /^([\d.]+)ms$/.exec(v.trim())
  return m ? parseFloat(m[1]) : undefined
}

function themeBlock(text) {
  const clean = stripComments(text)
  const at = clean.search(/@theme\s*\{/)
  if (at < 0) return new Map()
  const open = clean.indexOf('{', at)
  return new Map(parseDecls(clean.slice(open + 1, readBlock(clean, open))).map((d) => [d.prop, d.value]))
}

function lineHeight(raw, size) {
  const calc = /^calc\(\s*([\d.]+)\s*\/\s*([\d.]+)\s*\)$/.exec(raw.trim())
  if (calc) return Math.round(size * (parseFloat(calc[1]) / parseFloat(calc[2])))
  return px(raw)
}

export function buildFrame(sources, root = ROOT) {
  const vars = cascade(sources.rules, nextCtx(null, false))
  const theme = themeBlock(sources.texts[0])
  const tw = path.join(root, 'node_modules/tailwindcss/theme.css')
  const twTheme = fs.existsSync(tw) ? themeBlock(fs.readFileSync(tw, 'utf8').replace(/@theme\s+default\s+/, '@theme ')) : new Map()
  const need = (v, what) => {
    if (v === undefined) throw new Error(`frame: thieu ${what}`)
    return v
  }
  const get = (name) => vars.get(name) ?? theme.get(name) ?? twTheme.get(name)
  const type = {}
  for (const k of ['2xs', 'xs', 'sm', 'base', 'lg', 'xl']) {
    const size = px(need(get(`--text-${k}`), `--text-${k}`))
    type[k] = { size, line: lineHeight(need(get(`--text-${k}--line-height`), `--text-${k}--line-height`), size) }
  }
  const radius = {}
  for (const k of ['window', 'card', 'control', 'inner', 'pill']) radius[k] = px(need(vars.get(`--radius-${k}`), `--radius-${k}`))
  const motion = {}
  for (const k of ['instant', 'press', 'fast', 'base', 'slow', 'signal']) motion[k] = ms(need(vars.get(`--ccm-dur-${k}`), `--ccm-dur-${k}`))
  motion.stagger = ms(need(vars.get('--ccm-stagger'), '--ccm-stagger'))
  const ease = {}
  for (const k of ['standard', 'enter', 'exit']) {
    const m = /^cubic-bezier\((.*)\)$/.exec(need(vars.get(`--ccm-ease-${k}`), `--ccm-ease-${k}`))
    ease[k] = m[1].split(',').map((n) => parseFloat(n))
  }
  return {
    radius,
    space: { gap_shell: px(need(vars.get('--ccm-gap-shell'), '--ccm-gap-shell')), pane_ring_w: px(need(vars.get('--ccm-pane-ring-w'), '--ccm-pane-ring-w')) },
    type,
    motion,
    ease,
    z: { ...FRAME_SPEC.z },
    size: { ...FRAME_SPEC.size },
    elevation: { ...FRAME_CHROME.elevation },
    pane: { ...FRAME_CHROME.pane },
  }
}

function skyOf(rules) {
  const v = cascade(rules, nextCtx('galaxy', true))
  const list = (name) => splitTop(v.get(name) ?? '', ',').filter(Boolean)
  const sizes = (name, n) => {
    const raw = list(name).map((s) => s.split(/\s+/).map(px))
    return Array.from({ length: n }, (_, i) => raw[Math.min(i, raw.length - 1)])
  }
  const group = (kind, layers, szs) => {
    const tiles = []
    layers.forEach((layer, i) => {
      const last = tiles[tiles.length - 1]
      if (last && last.size[0] === szs[i][0] && last.size[1] === szs[i][1]) last.layers.push(layer)
      else tiles.push({ kind, size: szs[i], layers: [layer] })
    })
    return tiles
  }
  const stars = list('--ccm-sky')
  const twinkle = list('--ccm-sky-twinkle')
  return { enabled: true, tiles: [...group('stars', stars, sizes('--ccm-sky-size', stars.length)), ...group('twinkle', twinkle, sizes('--ccm-sky-twinkle-size', twinkle.length))] }
}

async function loadMeta(root) {
  const pal = await import(pathToFileURL(path.join(root, 'packages/mist-tokens/palettes.ts')).href)
  const th = await import(pathToFileURL(path.join(root, 'apps/web/src/core/lib/themes.ts')).href)
  return { pal, th }
}

function chromeOf(entry) {
  return Object.fromEntries(entry.schemes.map((s) => [s, buildChrome(entry[s], s)]))
}

export async function buildThemes(root = ROOT) {
  const sources = loadSources(root)
  const { pal, th } = await loadMeta(root)
  const missing = []
  const themes = {}
  const frame = buildFrame(sources, root)
  const classicTheme = themeBlock(sources.texts[0])
  for (const p of pal.NEXT_PALETTES) {
    if (GENERATED_IDS.includes(p.id)) continue
    const entry = { kind: 'palette', name_key: p.nameKey, schemes: [...p.schemes] }
    if (p.isDefault) entry.default = true
    if (p.stars) entry.stars = true
    for (const s of p.schemes) entry[s] = paletteScheme(sources.rules, p.id, s === 'dark', missing)
    entry.chrome = chromeOf(entry)
    if (p.stars) entry.sky = skyOf(sources.rules)
    themes[p.id] = entry
  }
  for (const t of th.THEMES.filter((x) => x.legacy)) {
    const entry = { kind: 'legacy', name: t.name }
    if (t.nameKey) entry.name_key = t.nameKey
    if (t.pair) entry.pair = t.pair
    entry.schemes = [t.mode]
    entry[t.mode] = legacyScheme(sources.rules, t.id, t.mode === 'dark', missing)
    entry.chrome = chromeOf(entry)
    entry.shape = legacyShape(sources.rules, classicTheme, t.id, t.mode === 'dark', frame, missing)
    themes[t.id] = entry
  }
  for (const g of [pal.NEXT_RANDOM_PALETTE, pal.NEXT_CUSTOM_PALETTE]) themes[g.id] = { kind: 'generated', name_key: g.nameKey, schemes: [...g.schemes] }
  if (missing.length) throw new Error(`thieu token (${missing.length}):\n${missing.slice(0, 40).join('\n')}`)
  return { schema: 1, frame, themes, aliases: { ...ALIASES } }
}

export function problems(doc) {
  const errs = []
  const ids = Object.keys(doc.themes)
  if (ids.length !== 22) errs.push(`can 22 id, co ${ids.length}`)
  if (Object.keys(doc.aliases).length !== 4) errs.push('can 4 alias')
  for (const [a, target] of Object.entries(doc.aliases)) if (!doc.themes[target]) errs.push(`alias ${a} tro toi id khong co: ${target}`)
  for (const [id, t] of Object.entries(doc.themes)) {
    if (t.kind === 'generated') continue
    for (const s of t.schemes) {
      const c = t.chrome?.[s]
      for (const k of ['hairline', 'raised', 'floating']) if (!parseColor(c?.elevation?.[k] ?? '')) errs.push(`${id}.chrome.${s}.elevation.${k} thieu`)
      for (const k of ['hover', 'selected', 'accent']) if (!parseColor(c?.tint?.[k] ?? '')) errs.push(`${id}.chrome.${s}.tint.${k} thieu`)
    }
    if (t.kind === 'legacy' && !t.shape) errs.push(`${id}.shape thieu`)
    if (t.kind !== 'legacy' && t.shape) errs.push(`${id}.shape chi danh cho theme cu`)
    for (const s of t.schemes) {
      const sc = t[s]
      for (const key of KEYS) {
        const v = sc?.[key]
        if (typeof v !== 'string' || v === '') errs.push(`${id}.${s}.${key} trong`)
        else if (kindOf(key) === 'color' && !parseColor(v)) errs.push(`${id}.${s}.${key} khong phai mau: ${v}`)
      }
    }
  }
  return errs
}

export function render(doc) {
  return `${JSON.stringify(doc, null, 2)}\n`
}

async function main(argv) {
  const check = argv.includes('--check')
  const outArg = argv.find((a) => a.startsWith('--out='))
  const out = outArg ? path.resolve(outArg.slice(6)) : OUT_JSON
  const schemaOut = path.join(path.dirname(out), 'themes.schema.json')
  const t0 = performance.now()
  const doc = await buildThemes()
  const errs = problems(doc)
  if (errs.length) {
    console.error(errs.slice(0, 40).join('\n'))
    return 1
  }
  const files = [
    [out, render(doc)],
    [schemaOut, render(buildSchema())],
  ]
  if (check) {
    const stale = files.filter(([f, text]) => !fs.existsSync(f) || fs.readFileSync(f, 'utf8') !== text)
    if (stale.length) {
      console.error(`lech nguon CSS: chay node scripts/tokens-export.mjs (${stale.map(([f]) => path.relative(ROOT, f)).join(', ')})`)
      return 1
    }
    console.log(`tokens-export --check ok: ${Object.keys(doc.themes).length} id, ${Object.keys(doc.aliases).length} alias, ${Math.round(performance.now() - t0)}ms`)
    return 0
  }
  fs.mkdirSync(path.dirname(out), { recursive: true })
  for (const [f, text] of files) fs.writeFileSync(f, text)
  console.log(`tokens-export ok: ${files.map(([f, t]) => `${path.relative(ROOT, f)} (${t.length} byte)`).join(', ')}, ${Object.keys(doc.themes).length} id, ${Math.round(performance.now() - t0)}ms`)
  return 0
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  process.exit(await main(process.argv.slice(2)))
}
