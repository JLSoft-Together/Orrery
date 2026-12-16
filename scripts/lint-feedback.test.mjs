import assert from 'node:assert/strict'
import { test } from 'node:test'
import { isAllowed, isTestFile, parseAllow, scanSource } from './lint-feedback.mjs'

test('rust full-screen spinner', () => {
  const src = 'div()\n    .size_full()\n    .child(Spinner::new())\n'
  assert.deepEqual(scanSource(src, 'rust').map((v) => v.rule), ['fullscreen-spinner'])
})

test('rust inline spinner passes', () => {
  const src = 'h_flex().gap_2().child(Spinner::new()).child(label)\n'
  assert.deepEqual(scanSource(src, 'rust'), [])
})

test('rust spinner far from full-size passes', () => {
  const src = `${'x\n'.repeat(10)}.size_full()\n${'y\n'.repeat(10)}Spinner::new()\n`
  assert.deepEqual(scanSource(src, 'rust'), [])
})

test('rust own timers', () => {
  const src = 'cx.background_executor().timer(D).await;\nstd::thread::sleep(d);\nlet x = 1;\n'
  assert.deepEqual(scanSource(src, 'rust').map((v) => v.line), [1, 2])
})

test('swift full-screen progress view', () => {
  const src = 'ProgressView()\n  .frame(maxWidth: .infinity, maxHeight: .infinity)\n'
  assert.deepEqual(scanSource(src, 'swift').map((v) => v.rule), ['fullscreen-spinner'])
})

test('swift inline progress view passes', () => {
  assert.deepEqual(scanSource('HStack { ProgressView().controlSize(.small); Text(x) }\n', 'swift'), [])
})

test('swift own timers', () => {
  const src = 'try? await Task.sleep(for: .seconds(1))\nTimer.scheduledTimer(withTimeInterval: 1, repeats: true) { _ in }\nDispatchQueue.main.asyncAfter(deadline: .now() + 1) {}\n'
  assert.equal(scanSource(src, 'swift').length, 3)
})

test('comments skipped', () => {
  assert.deepEqual(scanSource('// Task.sleep\n// Spinner::new().size_full()\n', 'swift'), [])
})

test('allow list', () => {
  const allow = parseAllow('# c\napps/a.rs own-timer\napps/b.rs\n')
  assert.ok(isAllowed(allow, 'apps/a.rs', 'own-timer'))
  assert.ok(!isAllowed(allow, 'apps/a.rs', 'fullscreen-spinner'))
  assert.ok(isAllowed(allow, 'apps/b.rs', 'fullscreen-spinner'))
})

test('test files skipped', () => {
  assert.ok(isTestFile('apps/win/src/features/x/view_tests.rs'))
  assert.ok(isTestFile('apps/mac/Sources/FeatureX/XTests.swift'))
  assert.ok(!isTestFile('apps/win/src/features/x/view.rs'))
})
