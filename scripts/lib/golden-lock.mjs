import { createHash } from 'node:crypto'
import { appendFileSync, existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

export const LOCK_FORMAT = 'orrery-golden-lock/1'
export const LOCK_FILE = 'golden.lock'
export const CHANGES_FILE = 'CHANGES.tsv'
export const CHANGES_HEADER = 'date\tmodule\told\tnew\tchanged\treason'

export function hashModule(dir) {
  const names = readdirSync(dir).filter((n) => n.endsWith('.json')).sort()
  if (!names.length) return null
  const parts = []
  for (const n of names) parts.push(Buffer.from(n), Buffer.from('\n'), readFileSync(join(dir, n)), Buffer.from('\n'))
  return { hash: `sha256:${createHash('sha256').update(Buffer.concat(parts)).digest('hex')}`, cases: names.length }
}

export function actualLock(root) {
  const out = {}
  if (!existsSync(root)) return out
  for (const d of readdirSync(root, { withFileTypes: true })) {
    if (!d.isDirectory()) continue
    const h = hashModule(join(root, d.name))
    if (h) out[d.name] = h
  }
  return out
}

export function readLock(root) {
  const file = join(root, LOCK_FILE)
  if (!existsSync(file)) return null
  const v = JSON.parse(readFileSync(file, 'utf8'))
  if (v.format !== LOCK_FORMAT) throw new Error(`${LOCK_FILE}: format is not ${LOCK_FORMAT}`)
  return v.modules
}

export function renderLock(modules) {
  const rows = Object.keys(modules)
    .sort()
    .map((k) => `"${k}": ${JSON.stringify({ hash: modules[k].hash, cases: modules[k].cases })}`)
  return `{\n"format": "${LOCK_FORMAT}",\n"modules": {\n${rows.join(',\n')}\n}\n}\n`
}

export const writeLock = (root, modules) => writeFileSync(join(root, LOCK_FILE), renderLock(modules))
export const short = (h) => (h ?? '').replace(/^sha256:/, '').slice(0, 12)

export function appendChange(root, row) {
  const file = join(root, CHANGES_FILE)
  if (!existsSync(file)) writeFileSync(file, `${CHANGES_HEADER}\n`)
  const reason = String(row.reason).replace(/[\t\r\n]+/g, ' ')
  appendFileSync(file, `${[row.date, row.module, short(row.old), short(row.next), row.changed, reason].join('\t')}\n`)
}

export function lockProblems(root) {
  const want = readLock(root)
  if (!want) return [`${LOCK_FILE} missing: run node scripts/golden-check.mjs --accept <module> --reason ... to create it`]
  const have = actualLock(root)
  const out = []
  for (const [m, h] of Object.entries(have)) {
    if (!want[m]) out.push(`${m}: not in ${LOCK_FILE}`)
    else if (want[m].hash !== h.hash || want[m].cases !== h.cases) out.push(`${m}: hash ${short(h.hash)} != lock ${short(want[m].hash)} (edited by hand? use --accept ${m} --reason ...)`)
  }
  for (const m of Object.keys(want)) if (!have[m]) out.push(`${m}: in ${LOCK_FILE} but no cases on disk`)
  return out
}

export function fieldDiff(a, b, path = '$', out = []) {
  if (JSON.stringify(a) === JSON.stringify(b)) return out
  const obj = (x) => x && typeof x === 'object'
  if (obj(a) && obj(b) && Array.isArray(a) === Array.isArray(b)) {
    const keys = Array.isArray(a) ? [...Array(Math.max(a.length, b.length)).keys()] : [...new Set([...Object.keys(a), ...Object.keys(b)])].sort()
    for (const k of keys) fieldDiff(a?.[k], b?.[k], Array.isArray(a) ? `${path}[${k}]` : `${path}.${k}`, out)
  } else out.push({ path, old: a, next: b })
  return out
}

export function updateLock(root, modules, changes) {
  const lock = readLock(root) ?? {}
  const have = actualLock(root)
  for (const m of modules) {
    if (have[m]) lock[m] = have[m]
    else delete lock[m]
  }
  writeLock(root, lock)
  for (const c of changes) appendChange(root, c)
}
