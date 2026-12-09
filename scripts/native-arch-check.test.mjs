import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { findComments, checkFile, isTestFile, isModelLike, countLines, scan, parseArgs } from './native-arch-check.mjs'

const rep = (n) => 'let a = 1;\n'.repeat(n)

test('countLines ignores trailing newline', () => {
  assert.equal(countLines('a\nb\n'), 2)
  assert.equal(countLines('a\nb'), 2)
  assert.equal(countLines(''), 0)
})

test('comments found, strings and lifetimes skipped (rs)', () => {
  const src = [
    'fn f<\'a>(x: &\'a str) -> char {',
    '    let s = "http://x // not";',
    '    let r = r#"/* no */"#;',
    "    let c = '/';",
    '    let q = \'"\';',
    '    // real',
    '    /// doc',
    '    /* block */',
    '    x.chars().next().unwrap()',
    '}'
  ].join('\n')
  const cs = findComments(src, 'rs')
  assert.deepEqual(cs.map((c) => c.line), [6, 7, 8])
})

test('nested block and multi-line string line numbers', () => {
  const cs = findComments('let a = "x\ny";\n/* a /* b */ c */\n//! d\n', 'rs')
  assert.deepEqual(cs.map((c) => c.line), [3, 4])
})

test('swift: tools-version allowed, triple-quote skipped', () => {
  const src = '// swift-tools-version: 6.0\nlet s = """\n// no\n"""\n// yes\n'
  assert.deepEqual(findComments(src, 'swift').map((c) => c.line), [5])
})

test('test file and model patterns', () => {
  assert.ok(isTestFile('apps/core/crates/x/src/tests.rs'))
  assert.ok(isTestFile('a/foo_tests.rs'))
  assert.ok(isTestFile('a/tests/b.rs'))
  assert.ok(isTestFile('apps/mac/Sources/Tests/X.swift'))
  assert.ok(!isTestFile('a/src/main.rs'))
  assert.ok(isModelLike('a/tab_store.rs'))
  assert.ok(isModelLike('a/PaneViewModel.swift'))
  assert.ok(isModelLike('a/vm.rs'))
  assert.ok(isModelLike('a/reducer_x.rs'))
  assert.ok(!isModelLike('a/environment.rs'))
})

test('line limits', () => {
  assert.equal(checkFile('a/x.rs', rep(400)).length, 0)
  assert.equal(checkFile('a/x.rs', rep(401))[0].rule, 'file-lines')
  assert.equal(checkFile('a/x_store.rs', rep(300)).length, 0)
  assert.equal(checkFile('a/x_store.rs', rep(301))[0].rule, 'model-lines')
  assert.equal(checkFile('a/tests.rs', rep(600)).length, 0)
  assert.equal(checkFile('a/tests.rs', rep(601))[0].rule, 'test-lines')
  assert.equal(checkFile('a/model_tests.rs', rep(500)).length, 0)
})

test('scan scopes: new crates only, --all, --spikes', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'nac-'))
  const w = (p, t) => {
    fs.mkdirSync(path.dirname(path.join(root, p)), { recursive: true })
    fs.writeFileSync(path.join(root, p), t)
  }
  w('apps/core/crates/ui-api/src/a.rs', rep(401))
  w('apps/core/crates/ui-api/target/b.rs', rep(500))
  w('apps/core/crates/core-store/src/c.rs', '// c\n')
  w('apps/win/src/d.rs', rep(2))
  w('apps/mac/Sources/E.swift', '// e\n')
  w('spikes/native/s1/f.rs', '// f\n')
  const base = scan(root)
  assert.deepEqual(base.violations.map((v) => v.file).sort(), ['apps/core/crates/ui-api/src/a.rs', 'apps/mac/Sources/E.swift'])
  assert.equal(base.scanned, 3)
  assert.equal(scan(root, { all: true }).violations.length, 3)
  assert.equal(scan(root, { spikes: true }).violations.length, 3)
  fs.rmSync(root, { recursive: true, force: true })
})

test('parseArgs', () => {
  assert.deepEqual(parseArgs(['--all', '--json', '--warn-only', '--spikes']), { all: true, spikes: true, json: true, warnOnly: true })
  assert.equal(parseArgs(['--x']).bad, '--x')
})
