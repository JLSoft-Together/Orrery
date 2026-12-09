import { existsSync, readFileSync, writeFileSync } from 'node:fs'

export const QUARANTINE_DAYS = 14
export const GROUP_FLAKY_MAX = 0.02

export const emptyLedger = () => ({ max: null, entries: {} })

export function loadLedger(file) {
  if (!file || !existsSync(file)) return emptyLedger()
  try {
    const j = JSON.parse(readFileSync(file, 'utf8'))
    return { max: j.max ?? null, entries: j.entries || {} }
  } catch {
    return emptyLedger()
  }
}

export function saveLedger(file, ledger) {
  writeFileSync(file, `${JSON.stringify(ledger, null, 2)}\n`)
}

export function quarantinedIds(ledger, now = Date.now()) {
  const out = new Set()
  for (const [id, e] of Object.entries(ledger.entries)) {
    if (e.quarantineUntil && Date.parse(e.quarantineUntil) > now) out.add(id)
  }
  return out
}

export function applyRun(ledger, results, now = Date.now()) {
  const entries = structuredClone(ledger.entries)
  const day = 86400000
  for (const [id, e] of Object.entries(entries)) {
    if (e.quarantineUntil && Date.parse(e.quarantineUntil) <= now) delete entries[id]
  }
  const ran = results.filter((r) => r.status === 'pass' || r.status === 'fail' || r.status === 'flaky')
  for (const r of ran) {
    const e = entries[r.id] || { consecutive: 0 }
    if (r.status === 'flaky') {
      e.consecutive += 1
      e.lastFlaky = new Date(now).toISOString()
      if (e.consecutive >= 2) e.quarantineUntil = new Date(now + QUARANTINE_DAYS * day).toISOString()
      entries[r.id] = e
    } else if (r.status === 'pass') {
      if (entries[r.id] && !e.quarantineUntil) delete entries[r.id]
    }
  }
  const groups = {}
  for (const r of ran) {
    const g = (groups[r.group] ||= { total: 0, flaky: 0 })
    g.total += 1
    if (r.status === 'flaky') g.flaky += 1
  }
  const rates = {}
  const overRate = []
  for (const [g, v] of Object.entries(groups)) {
    rates[g] = v.total ? v.flaky / v.total : 0
    if (rates[g] > GROUP_FLAKY_MAX) overRate.push(g)
  }
  const flakyNow = Object.keys(entries).length
  const ratchetBroken = ledger.max !== null && flakyNow > ledger.max
  const max = ledger.max === null ? flakyNow : Math.min(ledger.max, flakyNow)
  return { ledger: { max, entries }, rates, overRate, ratchetBroken, blocked: overRate.length > 0 || ratchetBroken }
}
