import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

export const COLUMNS = ['id', 'group', 'gate', 'status', 'ms', 'budgetMs', 'attempts', 'reason']

export function summarize(results) {
  const c = { pass: 0, fail: 0, flaky: 0, skip: 0 }
  for (const r of results) c[r.status] = (c[r.status] || 0) + 1
  return c
}

export function renderTable(results) {
  const rows = [COLUMNS, ...results.map((r) => COLUMNS.map((k) => String(r[k] ?? '')))]
  const w = COLUMNS.map((_, i) => Math.max(...rows.map((r) => r[i].length)))
  return rows.map((r) => r.map((c, i) => c.padEnd(w[i])).join('  ').trimEnd()).join('\n')
}

export function buildReport({ results, meta, flaky }) {
  return { meta, summary: summarize(results), flaky: flaky || null, results }
}

export function writeReport(dir, report) {
  mkdirSync(dir, { recursive: true })
  writeFileSync(join(dir, 'report.json'), `${JSON.stringify(report, null, 2)}\n`)
  const c = report.summary
  const text = `${renderTable(report.results)}\n\npass ${c.pass}  fail ${c.fail}  flaky ${c.flaky}  skip ${c.skip}\n`
  writeFileSync(join(dir, 'report.txt'), text)
  return text
}

export function readLastReport(dir) {
  const f = join(dir, 'report.json')
  if (!existsSync(f)) return null
  try {
    return JSON.parse(readFileSync(f, 'utf8'))
  } catch {
    return null
  }
}

export function keepFailShots(outDir, reportDir, id) {
  if (!existsSync(outDir)) return []
  const dest = join(reportDir, 'shots', id)
  mkdirSync(dest, { recursive: true })
  cpSync(outDir, dest, { recursive: true })
  return [dest]
}

export function removeTemp(dir) {
  rmSync(dir, { recursive: true, force: true })
}
