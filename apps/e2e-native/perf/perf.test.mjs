import assert from 'node:assert/strict'
import test from 'node:test'
import { Sampler, classify, COLUMNS, csvHeader, csvRow, findRoot, parseCpuTime, parseCsv, parseFootprint, parsePsTable, parsePsThreads, parseWinCsv } from './core.mjs'
import { evaluate, slopePerHour } from './stats.mjs'
import { buildReport } from './report.mjs'

const PS = `    1     0  24528  35:38.05 /sbin/launchd
 100     1 111616   1:02.50 /Applications/Orrery.app/Contents/MacOS/Orrery
 101   100   8400   0:03.00 /Applications/Orrery.app/Contents/MacOS/orrery-core
 102   100  20480   0:10.00 /bin/zsh
 200     1 300000   0:20.00 /System/Library/Frameworks/WebKit.framework/Versions/A/XPCServices/com.apple.WebKit.WebContent.xpc/Contents/MacOS/com.apple.WebKit.WebContent
 300     1   9000   0:01.00 /Applications/Agent Monitor.app/Contents/MacOS/Agent Monitor
garbage line`

test('parseCpuTime', () => {
  assert.equal(parseCpuTime('1:02.50'), 62.5)
  assert.equal(parseCpuTime('1:00:00.00'), 3600)
  assert.ok(Number.isNaN(parseCpuTime('x')))
})

test('parsePsTable', () => {
  const p = parsePsTable(PS)
  assert.equal(p.length, 6)
  const o = p.find((x) => x.pid === 100)
  assert.equal(o.name, 'Orrery')
  assert.equal(o.ppid, 1)
  assert.equal(o.rssMb, 111616 / 1024)
  assert.equal(o.cpuSec, 62.5)
  assert.equal(p.find((x) => x.pid === 300).name, 'Agent Monitor')
})

test('parseFootprint units', () => {
  const m = parseFootprint('zsh [10835]: 64-bit    Footprint: 2160 KB (16384 bytes per page)\nOrrery [100]: 64-bit    Footprint: 1.5 GB (x)\nfoo [7]: 64-bit    Footprint: 12 MB')
  assert.equal(m.get(10835), 2160 / 1024)
  assert.equal(m.get(100), 1536)
  assert.equal(m.get(7), 12)
})

test('parsePsThreads counts continuation lines', () => {
  const t = parsePsThreads('USER PID TT %CPU\njin 5 ?? 0.0 S 1 0:00 0:00 a\n   ?? 0.0 S 1 0:00 0:00\n   ?? 0.0 S 1 0:00 0:00\njin 6 ?? 0.0 S 1 0:00 0:00 b\n')
  assert.equal(t.get(5), 3)
  assert.equal(t.get(6), 1)
})

test('parseWinCsv', () => {
  const p = parseWinCsv('100,4,Orrery.exe,104857600,157286400,30000000,40,500\r\nbad,line\r\n101,100,msedgewebview2.exe,209715200,1,0,10,20')
  assert.equal(p.length, 2)
  assert.equal(p[0].privateMb, 100)
  assert.equal(p[0].rssMb, 150)
  assert.equal(p[0].cpuSec, 3)
  assert.equal(p[0].handles, 500)
})

test('findRoot and classify', () => {
  const p = parsePsTable(PS)
  assert.equal(findRoot(p, '^Orrery$'), 100)
  assert.equal(findRoot(p, '^nope$'), null)
  const tree = classify(p, 100)
  assert.deepEqual(tree.app.map((x) => x.pid), [100])
  assert.deepEqual(tree.core.map((x) => x.pid), [101])
  assert.deepEqual(tree.children.map((x) => x.pid), [102])
  assert.deepEqual(tree.webview, [])
  assert.deepEqual(classify(p, 100, 'global').webview.map((x) => x.pid), [200])
})

test('Sampler cpu percent from deltas', () => {
  const s = new Sampler()
  const mk = (cpu) => ({ app: [{ pid: 1, privateMb: 100, rssMb: 120, cpuSec: cpu, threads: 5, handles: 10 }], children: [], webview: [], core: [] })
  const r0 = s.tick(mk(10), 0)
  assert.equal(r0.cpu_app_pct, '')
  const r1 = s.tick(mk(10.5), 10)
  assert.equal(r1.cpu_app_pct, 5)
  assert.equal(r1.app_private_mb, 100)
  assert.equal(r1.handles, 10)
  assert.equal(r1.fds, '')
})

test('csv roundtrip', () => {
  const s = new Sampler()
  const row = s.tick({ app: [{ pid: 1, privateMb: 100.26, rssMb: 1, cpuSec: 0, threads: 1 }], children: [], webview: [], core: [] }, 0)
  const back = parseCsv(`${csvHeader()}\n${csvRow(row)}\n`)
  assert.equal(back.length, 1)
  assert.equal(back[0].app_private_mb, 100.3)
  assert.equal(back[0].window_state, null)
  assert.equal(csvHeader().split(',').length, COLUMNS.length)
})

const synth = ({ hours = 1, step = 10, base = 100, slope = 0, cpu = 0.5, host = null, window_state = 'hidden' } = {}) => {
  const rows = []
  for (let t = 0; t <= hours * 3600; t += step) {
    rows.push({ t_s: t, app_private_mb: base + (slope * t) / 3600, host_core_mb: host, cpu_app_pct: cpu, handles: 300, fds: null, window_state, webview_private_mb: 400, core_private_mb: 50, children_private_mb: 10 })
  }
  return rows
}

test('slopePerHour', () => {
  assert.ok(Math.abs(slopePerHour(synth({ slope: 3 }), 'app_private_mb') - 3) < 1e-6)
})

test('evaluate green', () => {
  const r = evaluate(synth())
  assert.equal(r.pass, true)
  assert.equal(r.mode, 'short')
  assert.equal(r.summary.host_idle_mb, 100)
  assert.equal(r.checks.find((c) => c.id === '1-a1-max-mb').status, 'na')
})

test('evaluate thresholds', () => {
  assert.equal(evaluate(synth({ base: 351 })).checks[0].status, 'fail')
  assert.equal(evaluate(synth({ base: 350 })).checks[0].status, 'pass')
  const s4 = evaluate(synth({ slope: 4.5 })).checks.find((c) => c.id === '2-slope-mb-per-hour')
  assert.equal(s4.status, 'fail')
  assert.equal(evaluate(synth({ slope: 3.5 })).checks.find((c) => c.id === '2-slope-mb-per-hour').status, 'pass')
  assert.equal(evaluate(synth({ cpu: 1.0 })).checks.find((c) => c.id === '3-cpu-mean-pct').status, 'fail')
  assert.equal(evaluate(synth({ base: 300, host: 40 })).checks.find((c) => c.id === '1-a1-max-mb').status, 'fail')
  assert.equal(evaluate(synth({ base: 300, host: 60 })).checks.find((c) => c.id === '1-a1-max-mb').status, 'pass')
})

test('full run uses 2 MB/h slope from hour 1', () => {
  const r = evaluate(synth({ hours: 8, step: 60, slope: 2.5 }))
  assert.equal(r.mode, 'full')
  assert.equal(r.checks.find((c) => c.id === '2-slope-mb-per-hour').status, 'fail')
  assert.equal(evaluate(synth({ hours: 8, step: 60, slope: 1.5 })).pass, true)
})

test('wake spike excluded from max', () => {
  const rows = synth()
  const i = rows.findIndex((r) => r.t_s === 1800)
  rows[i].window_state = 'shown'
  rows[i + 3].app_private_mb = 900
  assert.equal(evaluate(rows).checks[0].status, 'pass')
  rows[i + 20].app_private_mb = 900
  assert.equal(evaluate(rows).checks[0].status, 'fail')
})

test('empty rows fail', () => {
  assert.equal(evaluate([]).pass, false)
})

test('buildReport html', () => {
  const { result, html } = buildReport(synth(), { label: 'x<y' })
  assert.equal(result.pass, true)
  assert.match(html, /<svg/)
  assert.match(html, /x&lt;y/)
})
