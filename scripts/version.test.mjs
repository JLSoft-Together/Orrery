import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import test from 'node:test'
import { JSON_FILE, ROOT, XCCONFIG_FILE, compareWinFile, compute, jsonText, main, nsisText, parseArgs, parseTriple, readSource, xcconfigText } from './version.mjs'

const cap = () => { const l = []; return { l, log: (s) => l.push(s), err: (s) => l.push(s) } }

test('parseTriple: chi nhan major.minor.patch trong 0..65535', () => {
  assert.deepEqual(parseTriple('5.0.0'), { major: 5, minor: 0, patch: 0 })
  for (const bad of ['5.0', '5.0.0-preview.1', 'a.b.c', '65536.0.0', '']) assert.throws(() => parseTriple(bad), bad)
})

test('bang chan tri: file version Windows theo kenh', () => {
  const table = [
    [{ channel: 'tauri', source: '4.1.1' }, '4.1.1', '4.1.1.0', '4.1.1', '1', 'v4.1.1'],
    [{ channel: 'preview', previewN: 1 }, '5.0.0-preview.1', '5.0.0.1', '5.0.0', '1', 'preview-v5.0.0-preview.1'],
    [{ channel: 'preview', previewN: 12 }, '5.0.0-preview.12', '5.0.0.12', '5.0.0', '12', 'preview-v5.0.0-preview.12'],
    [{ channel: 'preview', previewN: 3, base: '5.1.0' }, '5.1.0-preview.3', '5.1.0.3', '5.1.0', '3', 'preview-v5.1.0-preview.3'],
    [{ channel: 'stable' }, '5.0.0', '5.0.0.65535', '5.0.0', '65535', 'v5.0.0'],
    [{ channel: 'stable', base: '5.2.0' }, '5.2.0', '5.2.0.65535', '5.2.0', '65535', 'v5.2.0'],
  ]
  for (const [input, version, win, mac, build, tag] of table) {
    const v = compute({ source: '4.1.1', ...input })
    assert.deepEqual([v.version, v.winFile, v.macShort, v.macBuild, v.tag], [version, win, mac, build, tag], JSON.stringify(input))
  }
})

test('ban chinh luon lon hon moi Preview cung 5.N, Preview tang theo so dem', () => {
  const stable = compute({ source: '4.1.1', channel: 'stable' }).winFile
  for (const n of [1, 2, 999, 65534]) {
    const p = compute({ source: '4.1.1', channel: 'preview', previewN: n }).winFile
    assert.equal(compareWinFile(p, stable), -1, p)
  }
  assert.equal(compareWinFile('5.0.0.2', '5.0.0.10'), -1)
  assert.equal(compareWinFile('5.1.0.1', stable), 1)
})

test('Preview: so dem ngoai 1..65534 va kenh la bi tu choi', () => {
  for (const n of [0, -1, 65535, 1.5, 'x']) assert.throws(() => compute({ source: '4.1.1', channel: 'preview', previewN: n }), String(n))
  assert.throws(() => compute({ source: '4.1.1', channel: 'beta' }))
})

test('danh tinh theo kenh: chi Preview doi id va ten, feed theo kenh', () => {
  const t = compute({ source: '4.1.1', channel: 'tauri' })
  const p = compute({ source: '4.1.1', channel: 'preview' })
  const s = compute({ source: '4.1.1', channel: 'stable' })
  assert.deepEqual([t.appId, p.appId, s.appId], ['dev.ccm.monitor', 'dev.ccm.monitor.preview', 'dev.ccm.monitor'])
  assert.deepEqual([t.displayName, p.displayName, s.displayName], ['Orrery', 'Orrery Preview', 'Orrery'])
  assert.deepEqual([t.feed, p.feed, s.feed], [null, 'feed-preview', 'feed-stable'])
  assert.deepEqual([t.prerelease, p.prerelease, s.prerelease], [false, true, false])
})

test('doc version nguon tu apps/shell/package.json', () => {
  assert.equal(readSource(ROOT), JSON.parse(fs.readFileSync(path.join(ROOT, 'apps/shell/package.json'), 'utf8')).version)
})

test('xcconfig khong chua // (comment) va co du khoa', () => {
  const x = xcconfigText(compute({ source: '4.1.1', channel: 'preview', previewN: 2 }))
  assert.ok(!x.includes('//'))
  for (const k of ['MARKETING_VERSION = 5.0.0', 'CURRENT_PROJECT_VERSION = 2', 'ORRERY_FULL_VERSION = 5.0.0-preview.2']) assert.ok(x.includes(k), k)
})

test('nsis define va json khop version', () => {
  const v = compute({ source: '4.1.1', channel: 'stable' })
  assert.match(nsisText(v), /!define ORRERY_FILE_VERSION "5\.0\.0\.65535"/)
  assert.equal(JSON.parse(jsonText(v)).version, '5.0.0')
})

test('parseArgs: env mac dinh la preview.1, co the ghi de', () => {
  const o = parseArgs([], {})
  assert.deepEqual([o.channel, o.previewN, o.base], ['preview', '1', '5.0.0'])
  const e = parseArgs(['--channel=stable', '--preview-n=4'], { ORRERY_CHANNEL: 'preview' })
  assert.deepEqual([e.channel, e.previewN], ['stable', '4'])
  assert.throws(() => parseArgs(['--nope']))
})

test('--write roi --check tren thu muc tam, drift thi loi', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'ver-'))
  try {
    fs.mkdirSync(path.join(root, 'apps/shell'), { recursive: true })
    fs.writeFileSync(path.join(root, 'apps/shell/package.json'), '{"version":"4.1.1"}')
    const nsis = path.join(root, 'v.nsh')
    const w = cap()
    assert.equal(main([`--root=${root}`, '--write', '--channel=preview', '--preview-n=3', '--nsis', nsis], w), 0)
    for (const f of [JSON_FILE, XCCONFIG_FILE]) assert.ok(fs.existsSync(path.join(root, f)), f)
    assert.ok(fs.readFileSync(nsis, 'utf8').includes('5.0.0.3'))
    assert.equal(main([`--root=${root}`, '--check', '--channel=preview', '--preview-n=3'], cap()), 0)
    const d = cap()
    assert.equal(main([`--root=${root}`, '--check', '--channel=preview', '--preview-n=4'], d), 1)
    assert.match(d.l[0], /drift/)
  } finally {
    fs.rmSync(root, { recursive: true, force: true })
  }
})

