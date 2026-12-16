import { existsSync, readdirSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { scanScenario } from './lint-test-ids.mjs'
import { analyze as analyzeParity, collect as collectParity, parseAllow } from './parity-ids-check.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const OLD_DIR = 'apps/shell/e2e'
const SCENARIOS = 'apps/e2e-native/scenarios'
const MAP = 'docs/qa/native/e2e-map.md'
const PARITY_ALLOW = 'scripts/parity-ids-check.allow'
const SPECS = [
  '.planning/native-ui/SPEC-08a-feature-port-p4-p7.md',
  '.planning/native-ui/SPEC-08b-feature-port-p8-p11.md',
  '.planning/native-ui/SPEC-09-testing-qa.md',
]
const EXEMPT_GROUPS = new Set(['smoke', 'sample', 'shots', 'shell'])
const IGNORED_FILES = new Set([])
const HELPERS = new Set(['cdp', 'run', 'ui-gen'])
const EMBED_CSVS = ['docs/qa/native/e2e-baseline-4.1-mac.csv', 'docs/qa/native/e2e-baseline-4.1-win.csv']

const globRe = (g) => new RegExp(`^${g.replace(/<[^>]*>/g, '*').replace(/[.+^${}()|[\]\\]/g, '\\$&').replace(/\*/g, '.*')}$`)
const nameMatches = (a, b) => globRe(a).test(b) || globRe(b).test(a)

export function oldScripts(root = ROOT) {
  const dir = path.join(root, OLD_DIR)
  if (!existsSync(dir)) return []
  return readdirSync(dir).filter((f) => f.endsWith('.cjs') && !IGNORED_FILES.has(f)).map((f) => f.replace(/\.cjs$/, '')).sort()
}

export function parseMap(text) {
  const sections = text.split(/^## /m)
  const scripts = new Map()
  const merged = new Map()
  const mapped = new Set()
  for (const sec of sections) {
    const title = sec.split('\n', 1)[0]
    for (const line of sec.split('\n')) {
      if (!line.startsWith('|')) continue
      const cs = line.replace(/^\||\|\s*$/g, '').split('|').map((c) => c.trim())
      const names = (s) => [...s.matchAll(/`([^`]+)`/g)].map((m) => m[1])
      if (title.startsWith('1.')) {
        const m = /^`([^`]+)`$/.exec(cs[0] ?? '')
        if (!m) continue
        scripts.set(m[1], { group: cs[1], decision: cs[2], scenarios: names(cs[3] ?? ''), gate: cs[4] })
        for (const n of names(cs[3] ?? '')) mapped.add(n)
      } else if (title.startsWith('2.')) {
        const m = /^`([^`]+)`$/.exec(cs[0] ?? '')
        if (m) merged.set(m[1], names(cs[1] ?? ''))
      }
    }
  }
  return { scripts, merged, mapped }
}

export function parseEmbed(text) {
  const rows = new Map()
  const lines = text.split(/\r?\n/).filter(Boolean)
  const head = (lines.shift() ?? '').split(',')
  const si = head.indexOf('script')
  const ai = head.indexOf('applies_embed')
  if (si < 0 || ai < 0) return null
  for (const l of lines) {
    const c = l.split(',')
    rows.set(c[si], c[ai])
  }
  return rows
}

export function parityNames(texts) {
  const out = new Set()
  for (const t of texts) for (const m of t.matchAll(/\bE:([a-z0-9][a-z0-9*<>_-]*)/g)) out.add(m[1].replace(/-$/, ''))
  return [...out].sort()
}

export function analyze({ old, map, scenarios, names, parityErrors = [], embed = null }) {
  const errors = [...parityErrors.map((e) => ({ rule: `parity:${e.rule}`, id: e.id, where: e.where }))]
  const warnings = []
  for (const s of old) if (!map.scripts.has(s)) errors.push({ rule: 'script-no-row', id: s, where: OLD_DIR })
  for (const s of map.scripts.keys()) if (!old.includes(s)) errors.push({ rule: 'row-no-script', id: s, where: MAP })
  for (const [s, r] of map.scripts) {
    if (r.decision === 'Giữ' || r.decision === 'Mới') {
      if (r.scenarios.length === 0) errors.push({ rule: 'keep-without-scenario', id: s, where: MAP })
    }
  }
  const ids = scenarios.map((s) => s.id)
  const existing = new Set(ids)
  const covered = new Set()
  for (const n of names) {
    if (ids.some((i) => nameMatches(n, i))) covered.add(n)
  }
  const mergedHits = new Map()
  for (const [scn, list] of map.merged) {
    if (!existing.has(scn)) {
      mergedHits.set(scn, false)
      continue
    }
    mergedHits.set(scn, true)
    for (const n of list) covered.add(n)
  }
  for (const [scn, hit] of mergedHits) if (!hit) warnings.push({ rule: 'merged-no-file', id: scn, where: MAP })
  const treo = names.filter((n) => !covered.has(n))
  const known = (id) => names.some((n) => nameMatches(n, id)) || map.merged.has(id)
  for (const s of scenarios) {
    if (EXEMPT_GROUPS.has(s.group)) continue
    if (!known(s.id)) errors.push({ rule: 'scenario-no-parity', id: s.id, where: s.file })
  }
  for (const [s, r] of map.scripts) {
    for (const n of r.scenarios) {
      if (!names.some((p) => nameMatches(p, n)) && !existing.has(n) && !map.merged.has(n) && n !== 'readme-shots') {
        warnings.push({ rule: 'map-name-not-in-parity', id: `${s} -> ${n}`, where: MAP })
      }
    }
  }
  let embedTotals = { embed: 'treo (no applies_embed CSV)' }
  if (embed) {
    let yes = 0
    let no = 0
    for (const [file, rows] of embed) {
      for (const s of old) if (!HELPERS.has(s) && !rows.has(s)) warnings.push({ rule: 'embed-csv-missing-row', id: s, where: file })
      for (const [s, v] of rows) {
        if (!old.includes(s)) warnings.push({ rule: 'embed-csv-unknown-script', id: s, where: file })
        if (v !== 'yes' && v !== 'no') errors.push({ rule: 'embed-csv-bad-value', id: `${s}=${v}`, where: file })
      }
      if (file === embed[0][0]) for (const v of rows.values()) v === 'no' ? no++ : yes++
    }
    embedTotals = { embed: `applies_embed yes ${yes}, no ${no}` }
  }
  return {
    errors,
    warnings,
    treo,
    totals: {
      ...embedTotals, scripts: old.length, rows: map.scripts.size, scenarios: scenarios.length, parityNames: names.length, covered: covered.size, treo: treo.length },
  }
}

export function collect(root = ROOT) {
  const read = (rel) => (existsSync(path.join(root, rel)) ? readFileSync(path.join(root, rel), 'utf8') : '')
  const scenarios = []
  const walk = (dir) => {
    const abs = path.join(root, dir)
    if (!existsSync(abs)) return
    for (const e of readdirSync(abs, { withFileTypes: true })) {
      const rel = `${dir}/${e.name}`
      if (e.isDirectory()) walk(rel)
      else if (e.name.endsWith('.e2e.mjs')) scenarios.push({ file: rel, ...scanScenario(read(rel)) })
    }
  }
  walk(SCENARIOS)
  const allowText = read(PARITY_ALLOW)
  const parity = analyzeParity({ ...collectParity(root), allow: allowText ? parseAllow(allowText) : [] })
  const embed = EMBED_CSVS.filter((f) => existsSync(path.join(root, f))).map((f) => [f, parseEmbed(read(f))]).filter(([, r]) => r)
  return {
    embed: embed.length ? embed : null,
    old: oldScripts(root),
    map: parseMap(read(MAP)),
    scenarios,
    names: parityNames(SPECS.map(read)),
    parityErrors: parity.errors,
  }
}

export function format(r, strict) {
  const out = []
  for (const e of r.errors) out.push(`ERROR ${e.rule} ${e.id} ${e.where}`)
  for (const w of r.warnings) out.push(`WARN ${w.rule} ${w.id} ${w.where}`)
  if (strict) for (const t of r.treo) out.push(`ERROR scenario-missing ${t} -`)
  const t = r.totals
  out.push(`e2e-coverage: ${t.scripts} old scripts, ${t.rows} map rows, ${t.scenarios} scenario files, parity names ${t.covered}/${t.parityNames} covered, ${t.treo} treo, ${t.embed ?? 'applies_embed -'}, ${r.errors.length} error(s), ${r.warnings.length} warning(s)`)
  return out.join('\n')
}

function main() {
  const strict = process.argv.includes('--strict')
  const r = analyze(collect())
  console.log(format(r, strict))
  if (process.argv.includes('--treo')) console.log(r.treo.join('\n'))
  process.exit(r.errors.length || (strict && r.treo.length) ? 1 : 0)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main()
