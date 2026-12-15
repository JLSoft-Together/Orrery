import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import test from 'node:test'
import { KINDS, ROOT, buildMatrix, buildsFor, expectFor, main, parseArgs, scanAbsExe, secondOutcome, summarize } from './instance-matrix.mjs'

const cap = () => { const l = []; return { l, log: (s) => l.push(s), err: (s) => l.push(s) } }

test('buildsFor: G3 4 ban, G5 them 5.0, G6+ bo Preview, G0 loi', () => {
  assert.deepEqual(buildsFor('G3'), ['4.0.11', '4.1.0', '4.2.N', 'Preview'])
  assert.deepEqual(buildsFor('G5'), ['4.0.11', '4.1.0', '4.2.N', 'Preview', '5.0'])
  assert.deepEqual(buildsFor('G6'), ['4.0.11', '4.1.0', '4.2.N', '5.0'])
  assert.deepEqual(buildsFor('G12'), ['4.0.11', '4.1.0', '4.2.N', '5.0'])
  assert.throws(() => buildsFor('G2'), /G3/)
  assert.throws(() => buildsFor('X'), /G0/)
})

test('G3 mac: 16 cap tuan tu + 10 dong thoi, moi cap x 3 kieu mo, + 1 crash', () => {
  const rows = buildMatrix('G3', 'mac')
  const s = summarize(rows, 'G3')
  assert.equal(s.byType.open, (16 + 10) * 3)
  assert.equal(s.byType['crash-preview-then-open'], 1)
  assert.equal(s.byType['open-within-2s'], undefined)
  for (const k of KINDS) assert.ok(rows.some((r) => r.kind === k))
  assert.equal(new Set(rows.map((r) => r.id)).size, rows.length)
})

test('G5 win: them 5.0, crash 4.2.N + 5.0, open-within-2s cho ban native', () => {
  const rows = buildMatrix('G5', 'win')
  assert.equal(rows.filter((r) => r.type === 'crash-preview-then-open').map((r) => r.second).join(), '4.2.N,5.0')
  assert.equal(rows.filter((r) => r.type === 'open-within-2s').length, 9)
  assert.equal(rows.filter((r) => r.type === 'open' && r.order === 'sequential').length, 25 * 3)
})

test('G6 khong con Preview', () => {
  const rows = buildMatrix('G6', 'mac')
  assert.ok(!rows.some((r) => r.first === 'Preview' || r.second === 'Preview'))
  assert.ok(!rows.some((r) => r.type === 'crash-preview-then-open'))
})

test('moi hang: dung 1 holder, khong ai bind lai 4317', () => {
  for (const r of buildMatrix('G5', 'win')) {
    assert.equal(r.expect.holders, 1)
    assert.equal(r.expect.rebind4317, false)
  }
})

test('secondOutcome khop bang chan tri flow.rs', () => {
  assert.equal(secondOutcome('4.2.N', '4.2.N', 'icon'), 'show-running')
  assert.equal(secondOutcome('5.0', '4.2.N', 'icon'), 'show-running')
  assert.equal(secondOutcome('Preview', '5.0', 'icon'), 'ask-quit-or-declined')
  assert.equal(secondOutcome('Preview', '5.0', 'deep-link'), 'link-to-running')
  assert.equal(secondOutcome('Preview', '5.0', 'autostart-hidden'), 'exit-silent')
  assert.equal(secondOutcome('4.1.0', '5.0', 'icon'), 'legacy-running-notice')
  assert.equal(secondOutcome('5.0', '4.1.0', 'icon'), 'blocked-by-legacy-mutex')
  assert.equal(secondOutcome('4.0.11', '4.1.0', 'icon'), 'forwarded-to-running')
})

test('dong thoi: nhan ca 2 chieu ket qua', () => {
  assert.deepEqual(expectFor('4.1.0', '5.0', 'icon', 'simultaneous').outcomes, ['blocked-by-legacy-mutex', 'legacy-running-notice'])
  assert.deepEqual(expectFor('5.0', '5.0', 'icon', 'simultaneous').outcomes, ['show-running'])
})

test('parseArgs', () => {
  assert.equal(parseArgs(['--gate=G5', '--os=win', '--dry']).gate, 'G5')
  assert.throws(() => parseArgs(['--x']), /unknown/)
  assert.throws(() => parseArgs(['--os=linux']), /win or mac/)
})

test('main --dry in ma tran, thoat 0; khong --dry thi treo exit 3', () => {
  const a = cap()
  assert.equal(main(['--gate=G3', '--os=mac', '--dry'], a), 0)
  assert.match(a.l[0], /4\.0\.11, 4\.1\.0, 4\.2\.N, Preview x .* 79 hàng/)
  assert.equal(a.l.length, 1 + 79)
  const b = cap()
  assert.equal(main(['--gate=G3', '--os=mac'], b), 3)
  assert.match(b.l.at(-1), /treo/)
  const c = cap()
  main(['--gate=G3', '--dry', '--json'], c)
  assert.equal(JSON.parse(c.l[0]).summary.rows, 79 + (process.platform === 'win32' ? 9 : 0))
})

function tree(files) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'im-'))
  for (const [rel, c] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true })
    fs.writeFileSync(path.join(root, rel), c)
  }
  return root
}

test('scanAbsExe bat file ghi exe vao config codex / codewhale, bo qua test', () => {
  const root = tree({
    'apps/core/crates/a/src/bad.rs': 'let e = std::env::current_exe().unwrap(); std::fs::write(home.join(".codex").join("config.toml"), e)',
    'apps/core/crates/a/src/ok1.rs': 'let e = std::env::current_exe().unwrap();',
    'apps/core/crates/a/src/ok4.rs': 'let e = current_exe(); let h = codex_home;\n#[cfg(test)] fs::write(a)',
    'apps/core/crates/a/src/ok2.rs': 'let h = codex_home;',
    'apps/core/crates/a/tests/t.rs': 'current_exe() .codex',
    'apps/core/crates/a/src/tests.rs': 'current_exe() .codewhale',
  })
  assert.deepEqual(scanAbsExe(root), ['apps/core/crates/a/src/bad.rs'])
  assert.equal(main(['--scan', `--root=${root}`], cap()), 1)
})

test('no_abs_exe_path_in_external_config: repo that sach', () => {
  assert.deepEqual(scanAbsExe(ROOT), [])
  assert.equal(main(['--scan'], cap()), 0)
})
