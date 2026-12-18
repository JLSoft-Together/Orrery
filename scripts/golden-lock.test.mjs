import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import test from 'node:test'
import { fileURLToPath } from 'node:url'
import { main as goldenCheck } from './golden-check.mjs'
import { actualLock, appendChange, fieldDiff, hashModule, lockProblems, readLock, renderLock, updateLock } from './lib/golden-lock.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const GOLDEN = path.join(ROOT, 'apps/core/crates/core-vm/tests/golden')

function scratch(prefix) {
  return fs.mkdtempSync(path.join(os.tmpdir(), `orrery-${prefix}-`))
}

function sample() {
  const root = scratch('golden')
  for (const [m, files] of Object.entries({ a: { 'x.json': '{"n":1}\n', 'y.json': '{"n":2}\n' }, b: { 'z.json': '{"n":3}\n' } })) {
    fs.mkdirSync(path.join(root, m))
    for (const [f, text] of Object.entries(files)) fs.writeFileSync(path.join(root, m, f), text)
  }
  updateLock(root, ['a', 'b'], [])
  return root
}

test('lock round trips and matches the disk', () => {
  const root = sample()
  assert.deepEqual(lockProblems(root), [])
  assert.equal(readLock(root).a.cases, 2)
  assert.equal(renderLock(readLock(root)), fs.readFileSync(path.join(root, 'golden.lock'), 'utf8'))
  fs.rmSync(root, { recursive: true })
})

test('a hand edit, a new file, a removed module and a missing lock are reported', () => {
  const root = sample()
  fs.writeFileSync(path.join(root, 'a/x.json'), '{"n":9}\n')
  assert.match(lockProblems(root).join('\n'), /a: hash .* != lock/)
  updateLock(root, ['a'], [])
  fs.writeFileSync(path.join(root, 'b/new.json'), '{}\n')
  assert.match(lockProblems(root).join('\n'), /b: hash/)
  fs.rmSync(path.join(root, 'a'), { recursive: true })
  assert.match(lockProblems(root).join('\n'), /a: in golden.lock but no cases on disk/)
  fs.rmSync(path.join(root, 'golden.lock'))
  assert.match(lockProblems(root)[0], /golden.lock missing/)
  fs.rmSync(root, { recursive: true })
})

test('module hash depends on names and content, not on json files elsewhere', () => {
  const root = sample()
  const before = hashModule(path.join(root, 'a')).hash
  fs.writeFileSync(path.join(root, 'a/readme.txt'), 'x')
  assert.equal(hashModule(path.join(root, 'a')).hash, before)
  fs.renameSync(path.join(root, 'a/y.json'), path.join(root, 'a/w.json'))
  assert.notEqual(hashModule(path.join(root, 'a')).hash, before)
  fs.rmSync(root, { recursive: true })
})

test('CHANGES.tsv rows are single lines with short hashes', () => {
  const root = sample()
  appendChange(root, { date: '2026-12-16', module: 'a', old: 'sha256:aaaaaaaaaaaaaaaaaaaa', next: 'sha256:bbbbbbbbbbbbbbbbbbbb', changed: 2, reason: 'one\tline\nonly' })
  const rows = fs.readFileSync(path.join(root, 'CHANGES.tsv'), 'utf8').trimEnd().split('\n')
  assert.equal(rows[0], 'date\tmodule\told\tnew\tchanged\treason')
  assert.equal(rows[1], '2026-12-16\ta\taaaaaaaaaaaa\tbbbbbbbbbbbb\t2\tone line only')
  fs.rmSync(root, { recursive: true })
})

test('fieldDiff lists the changed leaves', () => {
  const d = fieldDiff({ a: 1, b: [1, 2], c: { d: 'x' } }, { a: 1, b: [1, 3, 4], c: { d: 'y' }, e: true })
  assert.deepEqual(d.map((x) => x.path), ['$.b[1]', '$.b[2]', '$.c.d', '$.e'])
  assert.deepEqual(fieldDiff({ a: 1 }, { a: 1 }), [])
})

test('golden-check reports a hand edit and accepts it with a reason', () => {
  const root = sample()
  const out = []
  const io = { log: (s) => out.push(s), err: (s) => out.push(s) }
  assert.equal(goldenCheck(['--root', root], io), 0)
  fs.writeFileSync(path.join(root, 'a/x.json'), '{"n":9}\n')
  assert.equal(goldenCheck(['--root', root], io), 1)
  assert.equal(goldenCheck(['--root', root, '--accept', 'a'], io), 2)
  assert.equal(goldenCheck(['--root', root, '--accept', 'zz', '--reason', 'x'], io), 2)
  assert.equal(goldenCheck(['--root', root, '--accept', 'a', '--reason', 'new rule'], io, '2026-12-18'), 0)
  assert.deepEqual(lockProblems(root), [])
  assert.match(fs.readFileSync(path.join(root, 'CHANGES.tsv'), 'utf8'), /2026-12-18\ta\t\w{12}\t\w{12}\t2\tnew rule/)
  assert.equal(goldenCheck(['--root', root, '--accept', 'a', '--reason', 'again'], io), 0)
  assert.match(out.at(-1), /nothing to accept/)
  fs.rmSync(root, { recursive: true })
})

test('the committed golden.lock matches the committed cases', () => {
  assert.deepEqual(lockProblems(GOLDEN), [])
  assert.ok(Object.keys(actualLock(GOLDEN)).length > 100)
})

test('demo-fixture with the same seed records the same files twice', () => {
  const base = scratch('seed')
  const run = (n) => {
    const r = spawnSync(process.execPath, [path.join(ROOT, 'scripts/demo-fixture.mjs'), `--root=${base}/root${n}`, `--record=${base}/rec${n}`, '--seed=7', '--sessions=2', '--subagents=1', '--tick=20', '--duration=1'], { encoding: 'utf8', timeout: 60000 })
    assert.equal(r.status, 0, r.stderr)
  }
  run(1)
  run(2)
  const list = (dir) => fs.readdirSync(dir, { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).map((e) => path.relative(dir, path.join(e.parentPath, e.name))).sort()
  const a = list(`${base}/rec1`)
  assert.ok(a.length > 0)
  assert.deepEqual(a, list(`${base}/rec2`))
  for (const f of a) assert.equal(fs.readFileSync(`${base}/rec1/${f}`, 'utf8'), fs.readFileSync(`${base}/rec2/${f}`, 'utf8'), f)
  fs.rmSync(base, { recursive: true, force: true })
})
