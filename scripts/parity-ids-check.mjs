import { existsSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const DIR = '.planning/native-ui'
const FILES = { a: `${DIR}/SPEC-08a-feature-port-p4-p7.md`, b: `${DIR}/SPEC-08b-feature-port-p8-p11.md` }
const SPEC01 = `${DIR}/SPEC-01-host-core.md`
const SPEC09 = `${DIR}/SPEC-09-testing-qa.md`

const ALLOW = 'scripts/parity-ids-check.allow'
const ID_RE = /^\| ([A-Z]+-[0-9]{3}[a-z]?) \|/
const QA_RE = /^\| (QA[0-9A-Z]*-[A-Z]+-[0-9]+[a-z]?) \|/
const D_RE = /^\| (D[0-9]+) \|/
const MACHINE_RE = /(?:^|[\s`(,;])[GESU]:/
const QA_ONLY_RE = /(?:^|[\s`(,;])Q:/

const cells = (line) => line.replace(/^\|/, '').replace(/\|\s*$/, '').split('|').map((c) => c.trim())
const prefixOf = (id) => id.replace(/-[0-9]{3}[a-z]?$/, '')
const DROP_RE = /^Bỏ(?![\p{L}])/u
const isDropped = (cs) => cs.slice(1).some((c) => DROP_RE.test(c))

export function parseSpec(text) {
  const rows = []
  const qa = []
  text.split('\n').forEach((line, i) => {
    let m = ID_RE.exec(line)
    if (m) {
      const cs = cells(line)
      rows.push({ id: m[1], prefix: prefixOf(m[1]), line: i + 1, cells: cs, dropped: isDropped(cs), text: line })
      return
    }
    m = QA_RE.exec(line)
    if (m) qa.push({ id: m[1], line: i + 1 })
  })
  return { rows, qa }
}

export function parseDIds(text) {
  const out = []
  const start = text.search(/^## 13\./m)
  const body = start < 0 ? '' : text.slice(start)
  const end = body.slice(3).search(/^## /m)
  const section = end < 0 ? body : body.slice(0, end + 3)
  for (const line of section.split('\n')) {
    const m = D_RE.exec(line)
    if (m) out.push(m[1])
  }
  return out
}

export function parseAllow(text) {
  const out = []
  for (const raw of text.split('\n')) {
    const l = raw.trim()
    if (!l || l.startsWith('#')) continue
    const [rule, id, ...why] = l.split(/\s+/)
    out.push({ rule, id, why: why.join(' ') })
  }
  return out
}

export function analyze({ a, b, dIds = [], qaSpec09 = [], allow = [] }) {
  const errors = []
  const warnings = []
  const seen = new Map()
  const prefixes = { a: new Set(), b: new Set() }
  for (const [k, spec] of [['a', a], ['b', b]]) {
    for (const r of spec.rows) {
      prefixes[k].add(r.prefix)
      if (seen.has(r.id)) {
        const f = seen.get(r.id)
        errors.push({ rule: 'dup-id', id: r.id, where: `${f.k}:${f.line}`, again: `${k}:${r.line}` })
      } else seen.set(r.id, { k, line: r.line })
    }
  }
  for (const p of prefixes.a) if (prefixes.b.has(p)) errors.push({ rule: 'shared-prefix', id: p, where: 'a+b', again: '' })
  const qaSeen = new Map()
  for (const [k, list] of [['a', a.qa], ['b', b.qa], ['09', qaSpec09]]) {
    for (const q of list) {
      if (qaSeen.has(q.id)) errors.push({ rule: 'dup-qa-id', id: q.id, where: qaSeen.get(q.id), again: `${k}:${q.line}` })
      else qaSeen.set(q.id, `${k}:${q.line}`)
    }
  }
  const qa8a = a.qa.filter((q) => !q.id.startsWith('QA8A-'))
  for (const q of qa8a) errors.push({ rule: 'qa-prefix-a', id: q.id, where: `a:${q.line}`, again: '' })
  for (const q of b.qa) if (!q.id.startsWith('QA8B-')) errors.push({ rule: 'qa-prefix-b', id: q.id, where: `b:${q.line}`, again: '' })
  let qaOnly = 0
  for (const [k, spec] of [['a', a], ['b', b]]) {
    for (const r of spec.rows) {
      if (r.dropped) continue
      const last = r.cells[r.cells.length - 1] ?? ''
      const hasMachine = MACHINE_RE.test(last) || MACHINE_RE.test(r.text.slice(r.text.lastIndexOf('|', r.text.length - 3)))
      if (!hasMachine) {
        if (QA_ONLY_RE.test(r.text)) {
          qaOnly++
          if (!/\bvì\b|lý do|không thể|không đo|cảm giác|mắt|tay/i.test(last)) warnings.push({ rule: 'qa-only-no-reason', id: r.id, where: `${k}:${r.line}` })
        } else errors.push({ rule: 'no-machine-check', id: r.id, where: `${k}:${r.line}`, again: '' })
      }
    }
  }
  const svcText = [...a.rows, ...b.rows].filter((r) => r.prefix === 'SVC').map((r) => r.text).join('\n')
  for (const d of dIds) {
    if (!new RegExp(`\\b${d}\\b`).test(svcText)) errors.push({ rule: 'd-without-svc', id: d, where: 'spec01', again: '' })
  }
  const ok = (e) => allow.some((x) => x.rule === e.rule && x.id === e.id)
  const allowed = errors.filter(ok)
  return {
    errors: errors.filter((e) => !ok(e)),
    allowed,
    warnings,
    totals: { rows: a.rows.length + b.rows.length, qa: a.qa.length + b.qa.length + qaSpec09.length, d: dIds.length, qaOnly },
  }
}

export function collect(root = ROOT) {
  const read = (rel) => (existsSync(path.join(root, rel)) ? readFileSync(path.join(root, rel), 'utf8') : '')
  const a = parseSpec(read(FILES.a))
  const b = parseSpec(read(FILES.b))
  const qaSpec09 = parseSpec(read(SPEC09)).qa
  return { a, b, dIds: parseDIds(read(SPEC01)), qaSpec09 }
}

export function format(r, verbose = false) {
  const out = []
  for (const e of r.errors) out.push(`ERROR ${e.rule} ${e.id} ${e.where}${e.again ? ` ${e.again}` : ''}`)
  for (const w of r.allowed ?? []) out.push(`ALLOWED ${w.rule} ${w.id} ${w.where}`)
  if (verbose) for (const w of r.warnings) out.push(`WARN ${w.rule} ${w.id} ${w.where}`)
  out.push(`parity-ids-check: ${r.totals.rows} parity rows, ${r.totals.qa} QA rows, ${r.totals.d} D ids, ${r.totals.qaOnly} Q-only rows, ${r.errors.length} error(s), ${(r.allowed ?? []).length} allowed, ${r.warnings.length} warning(s)`)
  return out.join('\n')
}

function main() {
  const allowPath = path.join(ROOT, ALLOW)
  const allow = existsSync(allowPath) ? parseAllow(readFileSync(allowPath, 'utf8')) : []
  const r = analyze({ ...collect(), allow })
  console.log(format(r, process.argv.includes('--verbose')))
  process.exit(r.errors.length ? 1 : 0)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main()
