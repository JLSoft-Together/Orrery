import test from 'node:test'
import assert from 'node:assert/strict'
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, symlinkSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { MARKERS, parseArgs, run, scan, scanFile } from './check-no-bridge.mjs'

const fixture = () => {
  const d = mkdtempSync(path.join(tmpdir(), 'no-bridge-'))
  const clean = path.join(d, 'clean.bin')
  const dirty = path.join(d, 'dirty.bin')
  writeFileSync(clean, Buffer.concat([Buffer.from([0, 1, 2, 255]), Buffer.from('orrery release build'), Buffer.alloc(64)]))
  writeFileSync(dirty, Buffer.concat([Buffer.alloc(32), Buffer.from('xx.orrery-e2e-sandboxyy'), Buffer.from([0, 9])]))
  return { d, clean, dirty }
}
const sink = () => {
  const o = { out: [], err: [] }
  o.log = (s) => o.out.push(s)
  o.error = (s) => o.err.push(s)
  return o
}

test('clean binary passes', () => {
  const { clean } = fixture()
  const s = sink()
  assert.equal(run([clean], {}, s.log, s.error), 0)
  assert.match(s.out[0], /PASS/)
})

test('binary with bridge marker fails', () => {
  const { dirty } = fixture()
  const s = sink()
  assert.equal(run([dirty], {}, s.log, s.error), 1)
  assert.match(s.out[0], /FAIL/)
  assert.match(s.err[0], /orrery-e2e-sandbox/)
})

test('marker split across read chunks is found', () => {
  const { d } = fixture()
  const f = path.join(d, 'big.bin')
  const m = Buffer.from(MARKERS[1])
  const chunk = 8 * 1024 * 1024
  const b = Buffer.alloc(chunk + 64)
  m.copy(b, chunk - 5)
  writeFileSync(f, b)
  assert.deepEqual(scanFile(f), [MARKERS[1]])
})

test('app directory is walked and symlinks skipped', () => {
  const { d, clean, dirty } = fixture()
  const app = path.join(d, 'Orrery.app', 'Contents', 'MacOS')
  mkdirSync(app, { recursive: true })
  writeFileSync(path.join(app, 'a'), 'plain')
  symlinkSync(dirty, path.join(app, 'link'))
  assert.deepEqual(scan(path.join(d, 'Orrery.app')).hits, [])
  writeFileSync(path.join(app, 'b.dylib'), 'zz e2e sandbox: zz')
  const r = scan(path.join(d, 'Orrery.app'))
  assert.equal(r.hits.length, 1)
  assert.ok(r.hits[0].file.endsWith('b.dylib'))
  assert.equal(run([clean], {}, () => {}, () => {}), 0)
})

test('qa channel is skipped even with bridge', () => {
  const { dirty } = fixture()
  const s = sink()
  assert.equal(run([dirty, '--channel', 'qa'], {}, s.log, s.error), 0)
  assert.match(s.out[0], /SKIP/)
  assert.equal(run([dirty], { ORRERY_CHANNEL: 'qa' }, s.log, s.error), 0)
  assert.equal(run([dirty, '--channel=preview'], { ORRERY_CHANNEL: 'qa' }, s.log, s.error), 1)
})

test('usage and missing path exit 2', () => {
  const s = sink()
  assert.equal(run([], {}, s.log, s.error), 2)
  assert.equal(run(['--nope', 'x'], {}, s.log, s.error), 2)
  assert.equal(run(['/nonexistent/zzz'], {}, s.log, s.error), 2)
  assert.deepEqual(parseArgs(['a', '--channel', 'stable'], {}).channel, 'stable')
})

test('the mac agent stand-in, notice replies and poster capture stay behind ORRERY_E2E', () => {
  assert.ok(MARKERS.includes('ORRERY_E2E_AGENT_BIN'))
  const mac = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', 'apps', 'mac', 'Sources')
  const gated = ['AppShell/E2E/E2EAgentSeed.swift', 'AppShell/E2E/E2ENotices.swift', 'FeatureNotify/PosterCapture.swift']
  for (const file of gated) {
    const lines = readFileSync(path.join(mac, file), 'utf8').split('\n').filter((l) => l.trim() && !l.startsWith('import '))
    assert.equal(lines[0], '#if ORRERY_E2E', file)
    assert.equal(lines.at(-1), '#endif', file)
  }
  for (const file of ['FeatureNotify/Notifier.swift', 'FeatureNotify/CoreNotices.swift']) {
    let depth = 0
    for (const line of readFileSync(path.join(mac, file), 'utf8').split('\n')) {
      if (line === '#if ORRERY_E2E') depth++
      else if (line === '#endif') depth--
      else if (/capture/.test(line)) assert.ok(depth > 0, `${file}: ${line.trim()}`)
    }
  }
})
