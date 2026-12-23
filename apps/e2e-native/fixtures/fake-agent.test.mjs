import assert from 'node:assert/strict'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { delimiter, join } from 'node:path'
import test from 'node:test'
import { createSandbox } from '../lib/sandbox.mjs'
import { flatText, replyNotice } from './bridge.mjs'
import { MODE_FILE, PASTE_END, PASTE_START, RULE, feed, modeOf, screen, sessionIdFor, sessionIdFrom, sessionRecord } from './fake-agent.mjs'

test('the stand-in draws the composer the core reads before it presses Enter', () => {
  const rows = screen(['you said: a'], 'held text', 'sid').split('\r\n')
  const rules = rows.flatMap((r, i) => (r === RULE ? [i] : []))
  assert.equal(rules.length, 2)
  assert.deepEqual(rows.slice(rules[0] + 1, rules[1]), ['❯ held text'])
  assert.ok(rows.includes('fake agent ready') && rows.includes('session sid') && rows.includes('you said: a'))
})

test('typed and pasted input is sent only by an Enter outside the paste', () => {
  let state = feed({ buffer: '' }, `${PASTE_START}one\rtwo${PASTE_END}`)
  assert.deepEqual([state.buffer, state.lines], ['one two', []])
  state = feed(state, '\x7f!\x1b[A\r')
  assert.deepEqual([state.buffer, state.lines], ['', ['one tw!']])
  assert.deepEqual(feed({ buffer: '' }, '\r').lines, [])
})

test('the session file keeps one start time and takes the id the app passed', () => {
  const a = sessionRecord({ pid: 7, cwd: '/p', status: 'busy', now: 100, startedAt: 40, sessionId: 's' })
  const b = sessionRecord({ pid: 7, cwd: '/p', status: 'waiting', now: 900, startedAt: 40, sessionId: 's' })
  assert.deepEqual([a.startedAt, b.startedAt, a.waitingFor, b.waitingFor], [40, 40, undefined, 'input needed'])
  assert.equal(sessionIdFrom(['--session-id', 'abc'], 7), 'abc')
  assert.equal(sessionIdFrom(['resume', 'def'], 7), 'def')
  assert.equal(sessionIdFrom([], 7), sessionIdFor(7))
})

test('the mode file picks waiting, anything else is idle', () => {
  const dir = mkdtempSync(join(tmpdir(), 'fake-agent-'))
  try {
    assert.equal(modeOf(dir), 'idle')
    writeFileSync(join(dir, MODE_FILE), 'waiting\n')
    assert.equal(modeOf(dir), 'waiting')
    writeFileSync(join(dir, MODE_FILE), 'other')
    assert.equal(modeOf(dir), 'idle')
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
})

test('a mac sandbox puts the claude and codex stand-ins first on every PATH', () => {
  const sb = createSandbox({ platform: 'darwin' })
  try {
    const bin = sb.env.ORRERY_E2E_AGENT_BIN
    assert.equal(sb.env.PATH.split(delimiter)[0], bin)
    for (const name of ['claude', 'codex']) assert.match(readFileSync(join(bin, name), 'utf8'), /fake-agent\.mjs/)
    for (const rc of ['.zprofile', '.zshrc']) assert.ok(readFileSync(join(sb.env.HOME, rc), 'utf8').includes(bin))
    assert.equal(sb.env.SHELL, '/bin/zsh')
  } finally {
    sb.dispose()
  }
})

test('the reply notice is the latest one that can be answered', () => {
  const log = [{ id: 'a', reply: true }, { id: 'b', reply: false }, { id: 'c', reply: true }, { reply: true }]
  assert.equal(replyNotice(log), 'c')
  assert.equal(replyNotice(null), null)
  assert.equal(flatText('a\nb'), 'ab')
})
