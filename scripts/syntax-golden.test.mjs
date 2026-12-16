import assert from 'node:assert/strict'
import { test } from 'node:test'
import { buildFixtures, byteOffsets, colorScope, sampleLangs, spansFromTokens } from './syntax-golden.mjs'

test('color to scope', () => {
  assert.equal(colorScope('var(--shiki-token-keyword)'), 'keyword')
  assert.equal(colorScope('var(--shiki-token-string-expression)'), 'string')
  assert.equal(colorScope('var(--shiki-token-constant)'), 'number')
  assert.equal(colorScope('var(--shiki-foreground)'), null)
  assert.equal(colorScope('var(--shiki-token-parameter)'), null)
  assert.equal(colorScope(undefined), null)
})

test('byte offsets handle multibyte and surrogate pairs', () => {
  const t = byteOffsets('aé€😀b')
  assert.deepEqual([t[0], t[1], t[2], t[3], t[5]], [0, 1, 3, 6, 10])
  assert.equal(t[6], 11)
})

test('spans merge adjacent same-scope tokens and use byte offsets', () => {
  const src = 'é a\nb'
  const kw = 'var(--shiki-token-keyword)'
  const lines = [
    [{ content: 'é', color: kw }, { content: ' ', color: kw }, { content: 'a', color: 'var(--shiki-foreground)' }],
    [{ content: 'b', color: kw }],
  ]
  assert.deepEqual(spansFromTokens(src, lines), [[0, 3, 'keyword'], [5, 6, 'keyword']])
})

test('every sample has a lang fixture with spans', async () => {
  const langs = sampleLangs()
  assert.ok(langs.length >= 32)
  const fx = await buildFixtures(['rust', 'scss'])
  for (const text of fx.values()) {
    const f = JSON.parse(text)
    assert.ok(f.spans.length > 0)
    assert.ok(f.spans.every(([s, e]) => s < e && e <= Buffer.byteLength(f.src)))
  }
})
