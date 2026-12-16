#!/usr/bin/env node
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { resolvePlatform, splitList } from './lib/args.mjs'
import { createApp } from './lib/app.mjs'
import { Client } from './lib/client.mjs'
import { launchApp } from './lib/launch.mjs'
import { createSandbox } from './lib/sandbox.mjs'
import { baselineDirFor, buildShotsReport, compareAll, defaultOutDir, expandMatrix, loadScenes, recordBaseline, writeShotsReport } from './lib/shots.mjs'
import { captureAll } from './lib/shots-capture.mjs'
import { captureMac } from './lib/shots-mac.mjs'
import { captureWin } from './lib/shots-win.mjs'
import { startStub } from './lib/stub.mjs'

const FLAGS = new Set(['stub', 'help', 'harness'])
const VALUES = new Set(['set', 'scene', 'theme', 'locale', 'width', 'exe', 'platform', 'baseline', 'out', 'threshold', 'pixel-pct'])

export function parseShotsArgs(argv) {
  const out = { cmd: argv[0] && !argv[0].startsWith('--') ? argv[0] : 'check' }
  const rest = out.cmd === argv[0] ? argv.slice(1) : argv
  for (let i = 0; i < rest.length; i++) {
    const a = rest[i]
    if (!a.startsWith('--')) throw new Error(`unexpected ${a}`)
    const eq = a.indexOf('=')
    const name = eq > 0 ? a.slice(2, eq) : a.slice(2)
    if (FLAGS.has(name)) out[name] = true
    else if (VALUES.has(name)) {
      const v = eq > 0 ? a.slice(eq + 1) : rest[++i]
      if (v === undefined) throw new Error(`--${name} needs a value`)
      out[name] = v
    } else throw new Error(`unknown flag --${name}`)
  }
  return out
}

const USAGE = 'usage: shots.mjs <list|record|check> [--set sample|core|legacy|full] [--scene a,b] [--theme a,b] [--locale vi,en] [--width 1280,375] [--stub] [--harness] [--exe path] [--platform auto|win|mac] [--baseline dir] [--out dir] [--threshold n] [--pixel-pct n]'

export async function main(argv, { out = console.log } = {}) {
  const a = parseShotsArgs(argv)
  if (a.help) {
    out(USAGE)
    return 0
  }
  if (!['list', 'record', 'check'].includes(a.cmd)) {
    out(USAGE)
    return 1
  }
  const platform = resolvePlatform(a.platform || 'auto')
  const cfg = loadScenes()
  const entries = expandMatrix(cfg, { platform, set: a.set || (platform === 'mac' ? 'mac' : 'sample'), scenes: splitList(a.scene), themes: splitList(a.theme), locales: splitList(a.locale), widths: splitList(a.width).map(Number) })
  if (a.cmd === 'list') {
    for (const e of entries) out(e.name)
    out(`${entries.length} shots`)
    return 0
  }
  const macNative = platform === 'mac' && !a.exe && !a.stub
  const winHarness = platform !== 'mac' && Boolean(a.harness) && !a.exe && !a.stub
  if (!a.stub && !a.exe && !macNative && !winHarness) {
    out('need --exe <path> (qa build with feature e2e + qa-shot), --harness (win scene_shots test) or --stub')
    return 1
  }
  if (a.stub && a.cmd === 'record') {
    out('record refuses --stub: stub screenshots are not real baselines')
    return 1
  }
  const outDir = a.out || defaultOutDir()
  const capturedDir = join(outDir, 'captured')
  const baselineDir = a.baseline || baselineDirFor(platform)
  const th = { ...cfg.thresholds }
  if (a.threshold) th.uiCompareScore = Number(a.threshold)
  if (a['pixel-pct']) th.pixelPct = Number(a['pixel-pct'])

  const sandbox = createSandbox()
  let stub = null
  let proc = null
  let client = null
  let errors = {}
  if (macNative || winHarness) {
    errors = (macNative ? captureMac : captureWin)(entries, capturedDir, { log: out })
    sandbox.dispose()
  } else
  try {
    let port
    if (a.stub) {
      stub = await startStub({ token: sandbox.token, dataDir: sandbox.dataDir, outDir: sandbox.outDir, platform, temp: tmpdir() })
      port = stub.port
    } else {
      proc = await launchApp({ exe: a.exe, sandbox })
      port = proc.port
    }
    client = await Client.connect({ port, token: sandbox.token })
    const app = createApp(client, { outDir: sandbox.outDir })
    app.info = await client.hello()
    errors = await captureAll(app, entries, capturedDir, { idleMs: th.idleMs })
    await app.quit().catch(() => {})
  } finally {
    client?.close()
    if (stub) await stub.close()
    if (proc) await proc.stop()
    sandbox.dispose()
  }
  const tagged = entries.map((e) => ({ ...e, captureError: errors[e.name] }))
  if (a.cmd === 'record') {
    const failed = Object.keys(errors)
    const written = recordBaseline(capturedDir, baselineDir, tagged)
    out(`recorded ${written.length}/${entries.length} into ${baselineDir}${failed.length ? `; capture errors: ${failed.length}` : ''}`)
    for (const [n, r] of Object.entries(errors)) out(`  error ${n}: ${r}`)
    return failed.length ? 1 : 0
  }
  const rows = compareAll({ entries: tagged, capturedDir, baselineDir, thresholds: th, workDir: join(outDir, 'work') })
  const report = buildShotsReport({ rows, meta: { platform, set: a.set || 'sample', stub: Boolean(a.stub), baselineDir, thresholds: th, finishedAt: new Date().toISOString() } })
  const file = writeShotsReport(outDir, report)
  for (const r of rows) out(`${r.status.padEnd(5)} ${r.name}${r.reason ? ` ${r.reason}` : ''}${r.diff ? ` diff=${r.diff}` : ''}`)
  const s = report.summary
  out(`pass ${s.pass}  fail ${s.fail}  new ${s.new}  skip ${s.skip}  error ${s.error}\nreport: ${file}`)
  return s.fail + s.error > 0 ? 1 : 0
}

if (import.meta.url === `file://${process.argv[1]}`) {
  main(process.argv.slice(2)).then(
    (code) => process.exit(code),
    (e) => {
      console.error(e.message)
      process.exit(1)
    },
  )
}
