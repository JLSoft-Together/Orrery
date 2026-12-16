import assert from 'node:assert/strict'
import { test } from 'node:test'
import { parseArgs, parsePss, summarize } from './soak.mjs'

test('parsePss reads both dumpsys meminfo layouts', () => {
  assert.equal(parsePss('  TOTAL PSS:   212345            TOTAL RSS:   345678'), 212345)
  assert.equal(parsePss('       TOTAL    198765    180000     1000'), 198765)
  assert.equal(parsePss('No process found'), null)
})

test('parseArgs needs a serial and positive durations', () => {
  const a = parseArgs(['--serial', 'X', '--minutes', '15', '--interval', '30', '--swipe'])
  assert.equal(a.serial, 'X')
  assert.equal(a.minutes, 15)
  assert.equal(a.swipe, true)
  assert.throws(() => parseArgs(['--minutes', '0', '--serial', 'X']))
  assert.throws(() => parseArgs(['--bogus']))
})

test('summarize reports slope in KB per minute', () => {
  const s = summarize([
    { atMs: 0, pssKb: 100 * 1024 },
    { atMs: 60000, pssKb: 101 * 1024 },
    { atMs: 120000, pssKb: 102 * 1024 },
  ])
  assert.equal(s.samples, 3)
  assert.equal(s.minMb, 100)
  assert.equal(s.maxMb, 102)
  assert.equal(Math.round(s.slopeKbPerMin), 1024)
})
