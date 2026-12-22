import { existsSync, readdirSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const ALLOW = path.join(ROOT, 'scripts/lint-test-ids.allow')
const SCENARIOS = 'apps/e2e-native/scenarios'
const STUB = 'apps/e2e-native/lib/stub.mjs'
const WIN_DIR = 'apps/win/src'
const MAC_DIR = 'apps/mac/Sources'
const WIN_KIT = 'apps/win/src/ui/kit/'
const MAC_KIT = 'apps/mac/Sources/OrreryUI/Kit/'

const STR = String.raw`"((?:[^"\\]|\\.)*)"`
const RS_ID = new RegExp(String.raw`\be2e_(id|part)\(\s*${STR}\s*,\s*([^,)]*(?:\([^)]*\))?[^,)]*)(?:,\s*([^)]*(?:\([^)]*\))?[^)]*))?\)`, 'g')
const RS_LIT = /"(kit\.[a-z0-9][a-z0-9._{}-]*)"/g
const SW_ID = new RegExp(String.raw`\.kitID\(\s*${STR}\s*,\s*([^,)]*)(?:,\s*part:\s*("(?:[^"\\]|\\.)*"|[^)]*))?\)`)

export function normSeg(expr) {
  const e = (expr ?? '').trim()
  if (!e) return null
  let m = /^&?"((?:[^"\\]|\\.)*)"$/.exec(e)
  if (m) return m[1].replace(/\\\([^)]*\)/g, '*').replace(/\{[^}]*\}/g, '*')
  m = /^&?format!\(\s*"((?:[^"\\]|\\.)*)"/.exec(e)
  if (m) return m[1].replace(/\{[^}]*\}/g, '*')
  m = /^"((?:[^"\\]|\\.)*)"$/.exec(e)
  if (m) return m[1]
  return '*'
}

function swiftSeg(expr) {
  const e = (expr ?? '').trim()
  if (!e) return null
  const m = /^"((?:[^"\\]|\\.)*)"$/.exec(e)
  if (m) return m[1].replace(/\\\([^)]*\)/g, '*')
  return '*'
}

function entry(kind, name, partRaw, file, line) {
  const part = partRaw === null || partRaw === undefined ? null : partRaw.replace(/^(\*\.)+/, '')
  const id = ['kit', kind, name, part].filter((x) => x !== null && x !== undefined).join('.')
  return { id, kind, name, part, file, line, shape: `${kind}|${part ?? ''}` }
}

export function scanRust(src, file) {
  const out = []
  const lines = src.split('\n')
  lines.forEach((l, i) => {
    if (l.trimStart().startsWith('//') || /\bassert/.test(l)) return
    RS_ID.lastIndex = 0
    for (let m = RS_ID.exec(l); m; m = RS_ID.exec(l)) {
      const [, fn, kind, name, part] = m
      if (fn === 'part') out.push(entry(kind, normSeg(name) ?? '*', normSeg(part) ?? '*', file, i + 1))
      else out.push(entry(kind, normSeg(name) ?? '*', null, file, i + 1))
    }
    RS_LIT.lastIndex = 0
    for (let m = RS_LIT.exec(l); m; m = RS_LIT.exec(l)) {
      const rest = m[1].slice(4).replace(/\{[^}]*\}/g, '*')
      out.push({ id: `kit.${rest}`, kind: rest, name: null, part: null, file, line: i + 1, shape: `${rest}|` })
    }
  })
  return out
}

export function scanSwift(src, file) {
  const out = []
  out.dynamic = 0
  src.split('\n').forEach((l, i) => {
    if (l.trimStart().startsWith('//')) return
    if (/\.kitID\(\s*[a-z]/.test(l)) out.dynamic++
    const m = SW_ID.exec(l)
    if (!m) return
    out.push(entry(m[1], swiftSeg(m[2]) ?? '*', m[3] === undefined ? null : swiftSeg(m[3]), file, i + 1))
  })
  return out
}

export function scanScenario(src) {
  const ids = new Set()
  const add = (s) => {
    if (/^[a-z][a-z0-9*_-]*(\.[a-z0-9*_<>-]+)+$/i.test(s)) ids.add(s)
  }
  for (const m of src.matchAll(/\.(?:click|text|find|findAll|exists|count|scroll)\(\s*'([^']+)'/g)) add(m[1])
  for (const m of src.matchAll(/\bid:\s*'([^']+)'/g)) add(m[1])
  for (const m of src.matchAll(/\bwithin:\s*'([^']+)'/g)) add(m[1])
  for (const m of src.matchAll(/\.type\(\s*[^,()]+,\s*'([^']+)'/g)) add(m[1])
  for (const m of src.matchAll(/\.key\(\s*'[^']+'\s*,\s*'([^']+)'/g)) add(m[1])
  const meta = /export const meta = \{([^}]*)\}/.exec(src)?.[1] ?? ''
  const group = /group:\s*'([^']*)'/.exec(meta)?.[1] ?? ''
  const mid = /\bid:\s*'([^']*)'/.exec(meta)?.[1] ?? ''
  const plat = /platforms:\s*\[([^\]]*)\]/.exec(meta)?.[1]
  const platforms = plat ? [...plat.matchAll(/'([^']+)'/g)].map((m) => m[1]) : ['win', 'mac']
  if (mid) ids.delete(mid)
  return { ids: [...ids], group, id: mid, platforms }
}

export function scanStub(src) {
  return [...src.matchAll(/\bid:\s*'([^']+)'/g)].map((m) => m[1])
}

const wild = (s) => s.replace(/\*/g, 'x').replace(/<[^>]*>/g, 'x')
const toRe = (g) => new RegExp(`^${g.replace(/[.+^${}()|[\]\\]/g, '\\$&').replace(/\*/g, '.*')}$`)

export function idMatches(scenarioId, pattern) {
  return toRe(pattern).test(wild(scenarioId)) || toRe(scenarioId.replace(/<[^>]*>/g, '*')).test(wild(pattern))
}

export function featureOf(id) {
  const p = id.split('.')
  return p[0] === 'kit' ? `kit.${p[1] ?? '?'}` : p[0]
}

export function parseAllow(text) {
  const out = []
  for (const raw of text.split('\n')) {
    const l = raw.trim()
    if (!l || l.startsWith('#')) continue
    const [rule, target, ...why] = l.split(/\s+/)
    out.push({ rule, target, why: why.join(' ') })
  }
  return out
}

export function analyze({ win, mac, scenarios, stub, allow = [], winKitFiles = [], macKitFiles = [] }) {
  const errors = []
  const warnings = []
  const allowed = (rule, target) => allow.some((a) => a.rule === rule && a.target === target)
  const decl = { win: win.map((e) => e.id), mac: mac.map((e) => e.id) }
  const feat = new Map()
  const bump = (f) => {
    if (!feat.has(f)) feat.set(f, { feature: f, used: 0, win: 0, mac: 0, stub: 0 })
    return feat.get(f)
  }
  const seen = new Set()
  for (const sc of scenarios) {
    for (const id of sc.ids) {
      const stubbed = sc.group === 'sample'
      const f = bump(featureOf(id))
      const key = `${id}|${stubbed}`
      if (!seen.has(key)) {
        seen.add(key)
        if (stubbed) f.stub++
        else f.used++
      }
      if (stubbed) {
        if (!stub.some((s) => idMatches(id, s))) errors.push({ rule: 'scenario-id-missing', platform: 'stub', id, scenario: sc.file })
        continue
      }
      for (const p of sc.platforms) {
        if (!decl[p]) continue
        const ok = decl[p].some((d) => idMatches(id, d))
        if (ok) f[p]++
        else if (!allowed('scenario-id', id)) errors.push({ rule: 'scenario-id-missing', platform: p, id, scenario: sc.file })
      }
    }
  }
  const shapes = (list) => new Map(list.map((e) => [e.shape, e]))
  const sw = shapes(win)
  const sm = shapes(mac)
  const parity = []
  for (const [s, e] of sw) if (!sm.has(s)) parity.push({ shape: s, has: 'win', file: `${e.file}:${e.line}` })
  for (const [s, e] of sm) if (!sw.has(s)) parity.push({ shape: s, has: 'mac', file: `${e.file}:${e.line}` })
  for (const p of parity) if (!allowed('parity', p.shape)) warnings.push({ rule: 'parity', ...p })
  const kinds = new Set([...win, ...mac].map((e) => e.kind))
  const kindsWin = new Set(win.map((e) => e.kind))
  const kindsMac = new Set(mac.map((e) => e.kind))
  const kindsBoth = [...kinds].filter((k) => kindsWin.has(k) && kindsMac.has(k)).length
  for (const f of winKitFiles) if (!allowed('file-no-id', f)) warnings.push({ rule: 'file-no-id', platform: 'win', file: f })
  for (const f of macKitFiles) if (!allowed('file-no-id', f)) warnings.push({ rule: 'file-no-id', platform: 'mac', file: f })
  const coverage = [...feat.values()].sort((a, b) => a.feature.localeCompare(b.feature)).map((f) => ({
    ...f,
    pctWin: f.used ? Math.round((f.win / f.used) * 100) : null,
    pctMac: f.used ? Math.round((f.mac / f.used) * 100) : null,
  }))
  return {
    errors,
    warnings,
    coverage,
    parity: { kinds: kinds.size, both: kindsBoth, pct: kinds.size ? Math.round((kindsBoth / kinds.size) * 100) : 100 },
    totals: { win: win.length, mac: mac.length, scenarios: scenarios.length },
  }
}

function walk(dir, ext, out = []) {
  if (!existsSync(dir)) return out
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name)
    if (e.isDirectory()) walk(p, ext, out)
    else if (e.name.endsWith(ext)) out.push(p)
  }
  return out
}

export function collect(root = ROOT) {
  const win = []
  const mac = []
  const winKitFiles = []
  const macKitFiles = []
  const winDecl = new Set()
  const macDecl = new Set()
  const rel = (f) => path.relative(root, f).split(path.sep).join('/')
  for (const f of walk(path.join(root, WIN_DIR), '.rs')) {
    const r = rel(f)
    if (r.startsWith('apps/win/src/e2e/')) continue
    const found = scanRust(readFileSync(f, 'utf8'), r)
    win.push(...found)
    const raw = readFileSync(f, 'utf8')
    if (found.length || !/RenderOnce|impl Render\b|IntoElement/.test(raw)) winDecl.add(r)
    if (r.startsWith(WIN_KIT) && !r.endsWith('/mod.rs') && !r.endsWith('/e2e.rs')) winKitFiles.push(r)
  }
  for (const f of walk(path.join(root, MAC_DIR), '.swift')) {
    const r = rel(f)
    const src = readFileSync(f, 'utf8')
    const found = scanSwift(src, r)
    mac.push(...found)
    if (found.length || found.dynamic) macDecl.add(r)
    if (!/\bsome View\b|: View\b/.test(src)) macDecl.add(r)
    if (r.startsWith(MAC_KIT) && !r.endsWith('/KitID.swift')) macKitFiles.push(r)
  }
  const scenarios = []
  for (const f of walk(path.join(root, SCENARIOS), '.e2e.mjs')) {
    scenarios.push({ file: rel(f), ...scanScenario(readFileSync(f, 'utf8')) })
  }
  const stubPath = path.join(root, STUB)
  const stub = existsSync(stubPath) ? scanStub(readFileSync(stubPath, 'utf8')) : []
  return {
    win,
    mac,
    scenarios,
    stub,
    winKitFiles: winKitFiles.filter((f) => !winDecl.has(f)),
    macKitFiles: macKitFiles.filter((f) => !macDecl.has(f)),
  }
}

export function formatText(r) {
  const out = []
  for (const e of r.errors) out.push(`ERROR ${e.rule} [${e.platform}] ${e.id} (${e.scenario})`)
  for (const w of r.warnings) out.push(`WARN ${w.rule} ${w.shape ?? ''}${w.has ? ` only-${w.has}` : ''} ${w.file ?? ''}`.trim())
  out.push('coverage by feature (scenario ids found in app):')
  for (const c of r.coverage) out.push(`  ${c.feature.padEnd(16)} used=${c.used} stub=${c.stub} win=${c.pctWin ?? 'n/a'}${c.pctWin === null ? '' : '%'} mac=${c.pctMac ?? 'n/a'}${c.pctMac === null ? '' : '%'}`)
  out.push(`kit parity: ${r.parity.both}/${r.parity.kinds} kinds on both (${r.parity.pct}%)`)
  out.push(`lint-test-ids: win=${r.totals.win} mac=${r.totals.mac} decls, ${r.totals.scenarios} scenarios, ${r.errors.length} error(s), ${r.warnings.length} warning(s)`)
  return out.join('\n')
}

export function exitCode(r, strict) {
  if (r.errors.length) return 1
  if (strict && r.warnings.length) return 1
  return 0
}

function main() {
  const args = process.argv.slice(2)
  const known = new Set(['--json', '--strict'])
  const bad = args.filter((a) => !known.has(a))
  if (bad.length) {
    console.error(`usage: lint-test-ids.mjs [--json] [--strict]; unknown: ${bad.join(' ')}`)
    process.exit(2)
  }
  const allow = existsSync(ALLOW) ? parseAllow(readFileSync(ALLOW, 'utf8')) : []
  const r = analyze({ ...collect(), allow })
  const strict = args.includes('--strict')
  if (args.includes('--json')) console.log(JSON.stringify(r, null, 2))
  else console.log(formatText(r))
  process.exit(exitCode(r, strict))
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main()
