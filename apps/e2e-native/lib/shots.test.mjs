import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import test from 'node:test'
import { PNG } from 'pngjs'
import { main, parseShotsArgs } from '../shots.mjs'
import { createApp } from './app.mjs'
import { Client } from './client.mjs'
import { createSandbox } from './sandbox.mjs'
import { captureEntry } from './shots-capture.mjs'
import { captureMac, macCaptureEnv } from './shots-mac.mjs'
import { captureWin, winCaptureEnv } from './shots-win.mjs'
import { buildShotsReport, compareAll, expandMatrix, judge, loadScenes, parseShotName, pixelDiff, recordBaseline, runUiCompare, shotName, UI_COMPARE } from './shots.mjs'
import { startStub } from './stub.mjs'

const cfg = loadScenes()
const th = cfg.thresholds

function png(file, w, h, paint) {
  const p = new PNG({ width: w, height: h })
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const [r, g, b] = paint(x, y)
      const o = (y * w + x) * 4
      p.data[o] = r
      p.data[o + 1] = g
      p.data[o + 2] = b
      p.data[o + 3] = 255
    }
  }
  writeFileSync(file, PNG.sync.write(p))
}

const base = (x, y) => (y < 40 ? [30, 30, 40] : x < 60 ? [200, 200, 210] : [60, 90, 120])
const shifted = (x, y) => (y < 160 ? [250, 20, 20] : [10, 240, 10])
const hasPil = () => spawnSync('python3', ['-c', 'import PIL'], { encoding: 'utf8' }).status === 0 && existsSync(UI_COMPARE)
const needPil = !hasPil() && 'needs python3 + Pillow + ui-compare.py'

function fixture() {
  const dir = mkdtempSync(join(tmpdir(), 'orrery-shots-test-'))
  const cap = join(dir, 'cap')
  const ref = join(dir, 'ref')
  mkdirSync(cap)
  mkdirSync(ref)
  return { dir, cap, ref, done: () => rmSync(dir, { recursive: true, force: true }) }
}

test('name round trip and matrix rules', () => {
  const e = { scene: 'shell-empty', theme: 'galaxy', locale: 'vi', width: 1280 }
  assert.equal(shotName(e), 'shell-empty--galaxy--vi--1280')
  assert.deepEqual(parseShotName('shell-empty--galaxy--vi--1280.png'), e)
  assert.equal(parseShotName('bad--name'), null)
  const sample = expandMatrix(cfg, { set: 'sample' })
  assert.equal(sample.length, 3)
  assert.deepEqual(sample.map((s) => s.theme), ['galaxy', 'orrery-light', 'orrery-dark'])
  const full = expandMatrix(cfg, { set: 'full' })
  assert.ok(full.every((x) => x.locale === 'vi' || cfg.scenes.find((s) => s.id === x.scene).longText))
  assert.ok(full.every((x) => cfg.scenes.find((s) => s.id === x.scene).widths.includes(x.width)))
  assert.equal(new Set(full.map((x) => x.name)).size, full.length)
  const legacy = expandMatrix(cfg, { set: 'legacy' })
  assert.ok(legacy.every((x) => x.locale === 'vi' && x.width === 1280))
  assert.throws(() => expandMatrix(cfg, { set: 'nope' }), /unknown set/)
  assert.throws(() => expandMatrix(cfg, { set: 'sample', themes: ['zzz'] }), /unknown theme/)
  for (const platform of ['win', 'mac']) assert.ok(expandMatrix(cfg, { set: 'full', platform }).length <= 400)
  const legacyFull = full.filter((x) => cfg.themes.legacySample.includes(x.theme))
  assert.equal(cfg.legacyScenes.length, 5)
  assert.ok(legacyFull.length > 0 && legacyFull.every((x) => cfg.legacyScenes.includes(x.scene)))
})

test('judge thresholds', () => {
  const ok = { pixel: { sizeMismatch: false, pct: 0.2 } }
  assert.equal(judge(ok, { score: 98 }, th).ok, true)
  assert.equal(judge({ pixel: { sizeMismatch: false, pct: 0.31 } }, { score: 99 }, th).ok, false)
  assert.equal(judge(ok, { score: 96 }, th).ok, false)
  assert.equal(judge({ pixel: { sizeMismatch: true, a: [1, 1], b: [2, 2] } }, null, th).ok, false)
})

test('compare: identical PASS, shifted FAIL, missing baseline new', { skip: needPil }, () => {
  const f = fixture()
  try {
    const entries = ['a--galaxy--vi--1280', 'b--galaxy--vi--1280', 'c--galaxy--vi--1280'].map((name) => ({ name }))
    png(join(f.cap, `${entries[0].name}.png`), 180, 320, base)
    png(join(f.ref, `${entries[0].name}.png`), 180, 320, base)
    png(join(f.cap, `${entries[1].name}.png`), 180, 320, shifted)
    png(join(f.ref, `${entries[1].name}.png`), 180, 320, base)
    png(join(f.cap, `${entries[2].name}.png`), 180, 320, base)
    const rows = compareAll({ entries, capturedDir: f.cap, baselineDir: f.ref, thresholds: th })
    const by = Object.fromEntries(rows.map((r) => [r.name, r]))
    assert.equal(by[entries[0].name].status, 'pass')
    assert.equal(by[entries[0].name].score, 100)
    assert.equal(by[entries[1].name].status, 'fail')
    assert.ok(by[entries[1].name].diff && existsSync(by[entries[1].name].diff))
    assert.equal(by[entries[2].name].status, 'new')
    const rep = buildShotsReport({ rows, meta: {} })
    assert.deepEqual([rep.summary.pass, rep.summary.fail, rep.summary.new], [1, 1, 1])
  } finally {
    f.done()
  }
})

test('compare: tiny drift passes, small patch fails pixel gate', { skip: needPil }, () => {
  const f = fixture()
  try {
    const entries = [{ name: 'a--galaxy--vi--1280' }, { name: 'b--galaxy--vi--1280' }]
    png(join(f.ref, `${entries[0].name}.png`), 180, 320, base)
    png(join(f.cap, `${entries[0].name}.png`), 180, 320, (x, y) => base(x, y).map((v) => v + 3))
    png(join(f.ref, `${entries[1].name}.png`), 180, 320, base)
    png(join(f.cap, `${entries[1].name}.png`), 180, 320, (x, y) => (x < 20 && y < 20 ? [255, 255, 255] : base(x, y)))
    const rows = compareAll({ entries, capturedDir: f.cap, baselineDir: f.ref, thresholds: th })
    assert.equal(rows[0].status, 'pass')
    assert.equal(rows[1].status, 'fail')
    assert.match(rows[1].reason, /pixel/)
  } finally {
    f.done()
  }
})

test('size mismatch fails without ui-compare', () => {
  const f = fixture()
  try {
    png(join(f.cap, 'a--galaxy--vi--1280.png'), 10, 10, base)
    png(join(f.ref, 'a--galaxy--vi--1280.png'), 12, 10, base)
    const rows = compareAll({ entries: [{ name: 'a--galaxy--vi--1280' }], capturedDir: f.cap, baselineDir: f.ref, thresholds: th })
    assert.equal(rows[0].status, 'fail')
    assert.match(rows[0].reason, /size/)
    assert.equal(pixelDiff(join(f.cap, 'a--galaxy--vi--1280.png'), join(f.ref, 'a--galaxy--vi--1280.png')).sizeMismatch, true)
  } finally {
    f.done()
  }
})

test('record copies baselines, capture error reported', () => {
  const f = fixture()
  try {
    png(join(f.cap, 'a--galaxy--vi--1280.png'), 8, 8, base)
    const entries = [{ name: 'a--galaxy--vi--1280' }, { name: 'b--galaxy--vi--1280', captureError: 'unsupported: seed' }]
    assert.deepEqual(recordBaseline(f.cap, join(f.dir, 'new-base'), entries), ['a--galaxy--vi--1280'])
    const rows = compareAll({ entries, capturedDir: f.cap, baselineDir: join(f.dir, 'new-base'), thresholds: th })
    assert.equal(rows.find((r) => r.name === 'b--galaxy--vi--1280').status, 'error')
    assert.equal(rows.find((r) => r.name === 'a--galaxy--vi--1280').status, 'pass')
  } finally {
    f.done()
  }
})

test('runUiCompare reports missing script', () => {
  assert.match(runUiCompare('/nonexistent', 70, { script: '/nonexistent/x.py' }).error, /missing/)
})

test('cli: args, list, refusals, stub check yields new', async () => {
  assert.equal(parseShotsArgs(['list', '--set', 'core']).set, 'core')
  assert.throws(() => parseShotsArgs(['check', '--bogus']), /unknown flag/)
  const lines = []
  const out = (s) => lines.push(s)
  assert.equal(await main(['list', '--platform', 'win', '--set', 'sample'], { out }), 0)
  assert.match(lines.join('\n'), /shell-empty--orrery-dark--vi--1280/)
  assert.equal(await main(['check', '--platform', 'win'], { out }), 1)
  assert.equal(await main(['record', '--stub'], { out }), 1)
  const dir = mkdtempSync(join(tmpdir(), 'orrery-shots-cli-'))
  try {
    const l2 = []
    const code = await main(['check', '--platform', 'win', '--stub', '--out', dir, '--baseline', join(dir, 'none')], { out: (s) => l2.push(s) })
    assert.equal(code, 0)
    assert.match(l2.join('\n'), /new 3/)
    assert.ok(existsSync(join(dir, 'report.json')))
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
})

test('captureEntry drives prefs, key steps, screenshot against stub', async () => {
  const sb = createSandbox()
  const stub = await startStub({ token: sb.token, dataDir: sb.dataDir, outDir: sb.outDir, temp: tmpdir() })
  const dest = mkdtempSync(join(tmpdir(), 'orrery-shots-cap-'))
  try {
    const c = await Client.connect({ port: stub.port, token: sb.token })
    const app = createApp(c, { outDir: sb.outDir })
    const entry = expandMatrix(cfg, { set: 'sample' }).find((e) => e.theme === 'galaxy')
    await captureEntry(app, { ...entry, steps: [{ key: 'Ctrl+K' }] }, dest)
    assert.ok(existsSync(join(dest, `${entry.name}.png`)))
    assert.deepEqual(stub.state.log, ['Ctrl+K'])
    c.close()
  } finally {
    await stub.close()
    sb.dispose()
    rmSync(dest, { recursive: true, force: true })
  }
})

test('mac: scene filter by platform, native env, capture reports missing scenes', () => {
  const mac = expandMatrix(cfg, { set: 'mac', platform: 'mac' })
  assert.ok(mac.length > 0 && mac.every((e) => cfg.scenes.find((x) => x.id === e.scene).mac === true))
  assert.ok(mac.some((e) => e.scene === 'dialog-palette'))
  assert.ok(!mac.some((e) => e.scene.startsWith('shell-')))
  assert.ok(mac.every((e) => e.locale === 'vi' || cfg.scenes.find((x) => x.id === e.scene).longText))
  const win = expandMatrix(cfg, { set: 'full', platform: 'win' })
  assert.ok(win.every((e) => { const p = cfg.scenes.find((x) => x.id === e.scene).platforms; return !p || p.includes('win') }))
  assert.ok(win.some((e) => e.scene === 'git-log') && win.some((e) => e.scene.startsWith('win-')))
  assert.ok(!mac.some((e) => e.scene.startsWith('win-')))
  const probe = { id: 'mac-only-probe', mac: true, platforms: ['mac'], longText: false, widths: [1280] }
  const withProbe = { ...cfg, scenes: [...cfg.scenes, probe] }
  assert.ok(!expandMatrix(withProbe, { set: 'full', platform: 'win' }).some((e) => e.scene === probe.id))
  assert.ok(expandMatrix(withProbe, { set: 'full', platform: 'mac' }).some((e) => e.scene === probe.id))
  const env = macCaptureEnv(mac.slice(0, 2), '/x/cap', {})
  assert.equal(env.ORRERY_SCENES_OUT, '/x/cap')
  assert.equal(env.ORRERY_SCENES_ONLY.split(',').length, 2)
  const dir = mkdtempSync(join(tmpdir(), 'orrery-shots-mac-'))
  try {
    const calls = []
    const run = (cmd, args, opts) => {
      calls.push([cmd, args.join(' '), opts.env.ORRERY_SCENES_OUT])
      writeFileSync(join(opts.env.ORRERY_SCENES_OUT, `${mac[0].name}.png`), 'x')
      return { status: 0, stdout: '', stderr: '' }
    }
    const errors = captureMac(mac.slice(0, 2), join(dir, 'cap'), { run, jobs: 2, cwd: dir, log: () => {} })
    assert.deepEqual(Object.keys(errors), [mac[1].name])
    assert.equal(calls[0][0], 'swift')
    assert.match(calls[0][1], /test --filter SceneSnapshotTests -j 2/)
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
})

test('win harness: scenes share names with mac, env and capture report missing scenes', () => {
  const win = expandMatrix(cfg, { set: 'win', platform: 'win' })
  const ids = new Set(win.map((e) => e.scene))
  for (const id of ['rail', 'inbox', 'orbit-board', 'win-launch-switcher', 'win-diff-inline', 'win-rail-filter']) assert.ok(ids.has(id), id)
  assert.ok(win.every((e) => e.locale === 'vi' || cfg.scenes.find((x) => x.id === e.scene).longText))
  const env = winCaptureEnv(win.slice(0, 2), '/x/cap', {})
  assert.equal(env.ORRERY_SCENES_OUT, '/x/cap')
  assert.equal(env.ORRERY_SCENES_ONLY.split(',').length, 2)
  const dir = mkdtempSync(join(tmpdir(), 'orrery-shots-win-'))
  try {
    const calls = []
    const run = (cmd, args, opts) => {
      calls.push([cmd, args.join(' ')])
      writeFileSync(join(opts.env.ORRERY_SCENES_OUT, `${win[0].name}.png`), 'x')
      return { status: 0, stdout: '', stderr: '' }
    }
    const errors = captureWin(win.slice(0, 2), join(dir, 'cap'), { run, jobs: 2, cwd: dir, log: () => {} })
    assert.deepEqual(Object.keys(errors), [win[1].name])
    assert.equal(calls[0][0], 'cargo')
    assert.match(calls[0][1], /--features qa-shot --test scene_shots/)
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
})
