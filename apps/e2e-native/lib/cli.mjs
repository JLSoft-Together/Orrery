import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { parseArgs, resolvePlatform } from './args.mjs'
import { applyRun, loadLedger, quarantinedIds, saveLedger } from './flaky.mjs'
import { createIdleGuard } from './idle.mjs'
import { buildReport, readLastReport, renderTable, writeReport } from './report.mjs'
import { defaultReportDir, runAll } from './runner.mjs'
import { loadScenarios, selectScenarios } from './scenarios.mjs'

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')

export async function main(argv, { out = console.log, idle = createIdleGuard() } = {}) {
  const a = parseArgs(argv)
  if (a.help) {
    out('usage: run.mjs [ids] [--stub] [--platform auto|win|mac] [--group g] [--gate Gn] [--only a,b] [--exe path] [--jobs n] [--retry 0|1] [--shots-on-fail] [--list-skipped] [--os-input] [--exclusive] [--report dir]')
    return 0
  }
  const platform = resolvePlatform(a.platform)
  const reportDir = a.report || defaultReportDir()
  const flakyFile = a.flakyFile || join(ROOT, 'flaky.lock')
  const ledger = loadLedger(flakyFile)
  const all = await loadScenarios(a.scenarios || join(ROOT, 'scenarios'))
  const sel = selectScenarios(all, { group: a.group, gate: a.gate, only: a.only, platform, quarantined: quarantinedIds(ledger), stub: a.stub })

  if (a.listSkipped) {
    const last = readLastReport(a.report || '')
    const ranSkips = (last?.results || []).filter((r) => r.status === 'skip').map((r) => ({ id: r.id, group: r.group, gate: r.gate, reason: r.reason }))
    const rows = [...sel.skipped, ...ranSkips].map((s) => ({ ...s, status: 'skip', ms: '', budgetMs: '', attempts: '' }))
    out(rows.length ? renderTable(rows) : 'no skipped scenarios')
    return 0
  }
  if (!sel.run.length) {
    out('no scenarios selected')
    return 1
  }
  if (!a.stub && !a.exe) {
    out('need --exe <path> (no native shell yet: use --stub)')
    return 1
  }
  if (a.osInput && !a.exclusive) {
    out('--os-input requires --exclusive')
    return 1
  }
  let aborted = false
  let timer = null
  if (a.exclusive) {
    if (!idle.ok()) {
      out(`exclusive: ${idle.describe()}`)
      return 1
    }
    timer = setInterval(() => {
      if (!idle.ok()) aborted = true
    }, 2000)
  }
  let results
  try {
    results = await runAll(sel.run, {
      stub: a.stub,
      exe: a.exe,
      platform,
      jobs: a.jobs,
      retry: a.retry,
      shotsOnFail: a.shotsOnFail,
      osInput: a.osInput,
      reportDir,
      aborted: () => aborted,
      onResult: (r) => out(`${r.status.padEnd(5)} ${r.id} ${r.ms}ms${r.reason ? ` ${r.reason}` : ''}`),
    })
  } finally {
    if (timer) clearInterval(timer)
  }
  const all2 = [...results, ...sel.skipped.map((s) => ({ ...s, status: 'skip', ms: 0, budgetMs: '', attempts: 0 }))]
  let flaky = null
  if (!a.stub && !a.noFlakyWrite && !a.only.length) {
    flaky = applyRun(ledger, results)
    saveLedger(flakyFile, flaky.ledger)
  }
  const report = buildReport({ results: all2, meta: { platform, stub: Boolean(a.stub), finishedAt: new Date().toISOString() }, flaky: flaky && { rates: flaky.rates, overRate: flaky.overRate, ratchetBroken: flaky.ratchetBroken } })
  out(writeReport(reportDir, report))
  out(`report: ${reportDir}`)
  if (report.summary.fail > 0) return 1
  if (flaky?.blocked) return 2
  return 0
}
