import assert from 'node:assert/strict'
import test from 'node:test'
import { checkCoverage, checkShape, DESK_TOOLS, MATRIX, toolNames, WORKSPACE_TOOLS } from './mcp-matrix.mjs'

test('matrix covers exactly the 30 tools of tools.json, 11 workspace + 19 desk', () => {
  const names = toolNames()
  assert.equal(names.length, 30)
  assert.equal(WORKSPACE_TOOLS.length, 11)
  assert.equal(DESK_TOOLS.length, 19)
  assert.deepEqual(checkCoverage(names), { missing: [], extra: [], split: true })
})

test('coverage flags a missing and an extra tool', () => {
  const r = checkCoverage([...toolNames(), 'new_tool'].filter((n) => n !== 'todo_list'))
  assert.deepEqual(r.missing, ['new_tool'])
  assert.deepEqual(r.extra, ['todo_list'])
  assert.equal(r.split, false)
})

test('shape: ok tool must reply ok:true with keys and arrays', () => {
  assert.deepEqual(checkShape('list_sessions', { ok: true, tool: 'list_sessions', sessions: [] }), [])
  assert.ok(checkShape('list_sessions', { ok: true, sessions: {} }).some((e) => /not array/.test(e)))
  assert.ok(checkShape('open_session', { ok: true }).some((e) => /missing key preset/.test(e)))
  assert.ok(checkShape('open_session', { ok: true }).some((e) => /missing key cwd/.test(e)))
  assert.deepEqual(checkShape('open_session', { ok: true, preset: 'shell', cwd: '/p' }), [])
  assert.ok(checkShape('notify_owner', { ok: false, error: 'x' }).some((e) => /expected ok:true/.test(e)))
})

test('shape: any tool may return an error reply but it needs text, tool must match', () => {
  assert.deepEqual(checkShape('close_session', { ok: false, tool: 'close_session', error: 'not found' }), [])
  assert.ok(checkShape('close_session', { ok: false }).some((e) => /error text/.test(e)))
  assert.ok(checkShape('close_session', { ok: true, tool: 'other' }).some((e) => /tool=other/.test(e)))
  assert.ok(checkShape('close_session', null)[0].includes('not an object'))
  assert.equal(Object.keys(MATRIX).length, 30)
})
