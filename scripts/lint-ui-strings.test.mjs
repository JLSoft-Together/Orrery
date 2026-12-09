import assert from 'node:assert/strict'
import { test } from 'node:test'
import { findKeys, findLiterals } from './lint-ui-strings.mjs'

test('rust literals', () => {
  const src = 'a.child("Save")\nlabel("Orrery")\nlabel(t!("k.a"))\n// text("Hi")\nx.child("")\n'
  const got = findLiterals(src, 'rust', new Set(['Orrery']))
  assert.deepEqual(got, [{ line: 1, text: 'Save' }])
})

test('swift literals', () => {
  const src = 'Text("Hello")\nText(verbatim: L10n.t("a.b"))\nButton("Go") {}\n.help("1234")\n'
  assert.deepEqual(findLiterals(src, 'swift').map((l) => l.text), ['Hello', 'Go'])
})

test('keys', () => {
  assert.deepEqual(findKeys('t!("a.b", n = 1) t!("c.d")', 'rust'), ['a.b', 'c.d'])
  assert.deepEqual(findKeys('L10n.t("x.y")', 'swift'), ['x.y'])
})
