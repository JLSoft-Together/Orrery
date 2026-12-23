import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { baselineDirFor, compareAll, expandMatrix, loadScenes } from '../../lib/shots.mjs'
import { captureAll } from '../../lib/shots-capture.mjs'

export const meta = { id: 'shots-sample', group: 'shots', gate: 'G3', platforms: ['win', 'mac'], budgetMs: 180000 }

export async function run({ app, expect, skip, platform }) {
  const cfg = loadScenes()
  const entries = expandMatrix(cfg, { set: 'sample' })
  const dir = mkdtempSync(join(tmpdir(), 'orrery-shots-run-'))
  try {
    const errors = await captureAll(app, entries, dir, { idleMs: cfg.thresholds.idleMs })
    const tagged = entries.map((e) => ({ ...e, captureError: errors[e.name] }))
    if (platform === 'mac') {
      expect(Object.entries(errors).map(([name, why]) => `${name}: ${why}`)).toEqual([])
      skip('captured, not compared: the mac baselines are 1x offscreen renders of SceneSnapshotTests, app window captures are 2x')
    }
    const rows = compareAll({ entries: tagged, capturedDir: dir, baselineDir: baselineDirFor(platform), thresholds: cfg.thresholds })
    const bad = rows.filter((r) => r.status === 'fail' || r.status === 'error')
    expect(bad.map((r) => `${r.name}: ${r.reason}`)).toEqual([])
    if (rows.every((r) => r.status === 'new' || r.status === 'skip')) skip('no baseline yet: run shots.mjs record')
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
}
