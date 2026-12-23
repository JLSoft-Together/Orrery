import { spawnSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { homedir, tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { PNG } from 'pngjs'

export const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..')
export const SCENES_FILE = join(ROOT, 'scenarios', 'shots', 'scenes.json')
export const UI_COMPARE = join(homedir(), '.claude', 'jin', 'scripts', 'ui-compare.py')

export const baselineDirFor = (platform) =>
  platform === 'mac' ? resolve(ROOT, '..', 'mac', 'Tests', 'SceneSnapshotTests', 'baseline') : resolve(ROOT, '..', 'win', 'tests', 'shots', 'baseline')

export const defaultOutDir = () => join(ROOT, 'out', 'shots')

export const loadScenes = (file = SCENES_FILE) => JSON.parse(readFileSync(file, 'utf8'))

export const shotName = (e) => `${e.scene}--${e.theme}--${e.locale}--${e.width}`

export function parseShotName(name) {
  const parts = String(name).replace(/\.png$/, '').split('--')
  if (parts.length !== 4 || parts.some((p) => !p)) return null
  return { scene: parts[0], theme: parts[1], locale: parts[2], width: Number(parts[3]) }
}

const pick = (list, only) => (only?.length ? list.filter((x) => only.includes(x)) : list)

const onPlatform = (s, platform) => (platform === 'mac' ? s.mac === true : !s.platforms || s.platforms.includes(platform || 'win'))

export function expandMatrix(cfg, { set = 'sample', scenes, themes, locales, widths, platform } = {}) {
  const def = cfg.sets[set]
  if (!def) throw new Error(`unknown set ${set}: ${Object.keys(cfg.sets).join(', ')}`)
  const themeList = pick(themes?.length ? themes : def.themes, null)
  const sceneList = cfg.scenes.filter((s) => onPlatform(s, platform)).filter((s) => (scenes?.length ? scenes.includes(s.id) : def.scenes ? def.scenes.includes(s.id) : true))
  const out = []
  for (const sc of sceneList) {
    const locs = (locales?.length ? locales : def.locales || cfg.locales).filter((l) => l === 'vi' || sc.longText)
    const ws = (widths?.length ? widths : def.widths || sc.widths).filter((w) => sc.widths.includes(w))
    for (const theme of themeList) {
      if (!scenes?.length && cfg.themes.legacySample.includes(theme) && !cfg.legacyScenes.includes(sc.id)) continue
      for (const locale of locs) {
        for (const width of ws) {
          out.push({ scene: sc.id, theme, locale, width, height: cfg.widths[String(width)], seed: sc.seed, steps: sc.steps })
        }
      }
    }
  }
  const unknown = themeList.filter((t) => ![...cfg.themes.core, ...cfg.themes.legacySample, ...cfg.themes.swatchOnly].includes(t))
  if (unknown.length) throw new Error(`unknown theme ${unknown.join(',')}`)
  return out.map((e) => ({ ...e, name: shotName(e) }))
}

export function pixelDiff(aPath, bPath, tolerance = 4) {
  const a = PNG.sync.read(readFileSync(aPath))
  const b = PNG.sync.read(readFileSync(bPath))
  if (a.width !== b.width || a.height !== b.height) return { sizeMismatch: true, a: [a.width, a.height], b: [b.width, b.height], pct: 100 }
  let bad = 0
  const n = a.width * a.height
  for (let i = 0; i < n; i++) {
    const o = i * 4
    if (
      Math.abs(a.data[o] - b.data[o]) > tolerance ||
      Math.abs(a.data[o + 1] - b.data[o + 1]) > tolerance ||
      Math.abs(a.data[o + 2] - b.data[o + 2]) > tolerance ||
      Math.abs(a.data[o + 3] - b.data[o + 3]) > tolerance
    ) {
      bad++
    }
  }
  return { sizeMismatch: false, pct: n ? (bad / n) * 100 : 0, pixels: bad }
}

export function stagePairs(names, capturedDir, baselineDir, workDir) {
  mkdirSync(workDir, { recursive: true })
  const staged = []
  const missing = []
  for (const name of names) {
    const ours = join(capturedDir, `${name}.png`)
    const ref = join(baselineDir, `${name}.png`)
    if (!existsSync(ours)) continue
    if (!existsSync(ref)) {
      missing.push(name)
      continue
    }
    copyFileSync(ours, join(workDir, `ours-${name}.png`))
    copyFileSync(ref, join(workDir, `ref-${name}.png`))
    staged.push(name)
  }
  return { staged, missing }
}

export function runUiCompare(workDir, threshold, { python = process.env.JIN_PY || 'python3', script = UI_COMPARE } = {}) {
  if (!existsSync(script)) return { error: `missing ${script}` }
  const r = spawnSync(python, ['-I', script, workDir, '--threshold', String(threshold), '--json'], { encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 })
  if (r.error) return { error: r.error.message }
  try {
    return { json: JSON.parse(r.stdout), status: r.status }
  } catch {
    return { error: `ui-compare: ${(r.stderr || r.stdout || 'no output').slice(0, 300)}` }
  }
}

export function judge(pair, ui, th) {
  if (pair.pixel.sizeMismatch) return { ok: false, reason: `size ${pair.pixel.a.join('x')} vs baseline ${pair.pixel.b.join('x')}` }
  const scoreOk = ui == null || ui.score >= th.uiCompareScore
  const pixOk = pair.pixel.pct <= th.pixelPct
  if (scoreOk && pixOk) return { ok: true }
  const why = []
  if (!pixOk) why.push(`pixel ${pair.pixel.pct.toFixed(3)}% > ${th.pixelPct}%`)
  if (!scoreOk) why.push(`score ${ui.score} < ${th.uiCompareScore}`)
  return { ok: false, reason: why.join('; ') }
}

export function compareAll({ entries, capturedDir, baselineDir, thresholds, workDir, runner = runUiCompare }) {
  const own = !workDir
  const work = workDir || mkdtempSync(join(tmpdir(), 'orrery-shots-'))
  try {
    const names = entries.map((e) => e.name)
    const { staged, missing } = stagePairs(names, capturedDir, baselineDir, work)
    const rows = []
    for (const e of entries) {
      if (!existsSync(join(capturedDir, `${e.name}.png`))) {
        rows.push({ name: e.name, status: e.captureError ? 'error' : 'skip', reason: e.captureError || 'not captured' })
      } else if (missing.includes(e.name)) {
        rows.push({ name: e.name, status: 'new', reason: 'no baseline: run shots.mjs record' })
      }
    }
    let ui = { json: { pairs: [] } }
    const identical = new Set()
    const pixel = {}
    for (const name of staged) {
      pixel[name] = pixelDiff(join(work, `ours-${name}.png`), join(work, `ref-${name}.png`), thresholds.channelTolerance)
      if (!pixel[name].sizeMismatch && pixel[name].pct === 0) identical.add(name)
    }
    const needUi = staged.filter((n) => !identical.has(n) && !pixel[n].sizeMismatch)
    if (needUi.length) {
      for (const name of staged) {
        if (!needUi.includes(name)) {
          rmSync(join(work, `ours-${name}.png`), { force: true })
          rmSync(join(work, `ref-${name}.png`), { force: true })
        }
      }
      ui = runner(work, thresholds.uiCompareScore)
    }
    const uiByName = Object.fromEntries((ui.json?.pairs || []).map((p) => [p.name, p]))
    for (const name of staged) {
      const p = { pixel: pixel[name] }
      const u = identical.has(name) ? { score: 100, structure: 100, layout: 100, color: 100 } : uiByName[name]
      if (!identical.has(name) && !pixel[name].sizeMismatch && !u) {
        rows.push({ name, status: 'error', reason: ui.error || 'ui-compare returned no row' })
        continue
      }
      const v = judge(p, u, thresholds)
      const diffFile = join(work, `diff-${name}.png`)
      rows.push({
        name,
        status: v.ok ? 'pass' : 'fail',
        reason: v.reason || '',
        score: u?.score ?? null,
        structure: u?.structure ?? null,
        layout: u?.layout ?? null,
        color: u?.color ?? null,
        pixelPct: Number(pixel[name].pct.toFixed(4)),
        diff: !v.ok && existsSync(diffFile) && capturedDir ? keepDiff(diffFile, capturedDir, name) : null,
      })
    }
    return rows
  } finally {
    if (own) rmSync(work, { recursive: true, force: true })
  }
}

function keepDiff(file, capturedDir, name) {
  const dir = join(capturedDir, 'diff')
  mkdirSync(dir, { recursive: true })
  const dest = join(dir, `${name}.png`)
  copyFileSync(file, dest)
  return dest
}

export function buildShotsReport({ rows, meta }) {
  const summary = { pass: 0, fail: 0, new: 0, skip: 0, error: 0 }
  for (const r of rows) summary[r.status] = (summary[r.status] || 0) + 1
  return { meta, summary, results: rows }
}

export function writeShotsReport(dir, report) {
  mkdirSync(dir, { recursive: true })
  const file = join(dir, 'report.json')
  writeFileSync(file, `${JSON.stringify(report, null, 2)}\n`)
  return file
}

export function recordBaseline(capturedDir, baselineDir, entries) {
  mkdirSync(baselineDir, { recursive: true })
  const written = []
  for (const e of entries) {
    const src = join(capturedDir, `${e.name}.png`)
    if (!existsSync(src)) continue
    copyFileSync(src, join(baselineDir, `${e.name}.png`))
    written.push(e.name)
  }
  return written
}

export const listPngs = (dir) => (existsSync(dir) ? readdirSync(dir).filter((f) => f.endsWith('.png')) : [])
