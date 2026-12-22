import { softSkip } from '../../fixtures/bridge.mjs'
import { checkCoverage, checkShape, MATRIX, toolNames, WORKSPACE_TOOLS } from '../../fixtures/mcp-matrix.mjs'

export const meta = { id: 'mcp-tools-matrix', group: 'mcp', gate: 'G3', platforms: ['win', 'mac'], budgetMs: 180000 }

export async function run({ app, expect, skip }) {
  const names = toolNames()
  expect(names.length >= 30).toBe(true)
  const cov = checkCoverage(names)
  expect(cov.missing).toEqual([])
  expect(cov.extra).toEqual([])
  expect(cov.split).toBe(true)

  const until = Date.now() + 10000
  const ready = () => app.call('mcp', { tool: 'list_sessions', args: {} }).then(() => true, (e) => e.code !== 'unsupported')
  while (Date.now() < until && !(await ready())) await new Promise((r) => setTimeout(r, 300))
  await app.call('mcp', { tool: 'list_sessions', args: {} }).catch(softSkip(skip, 'mcp bridge'))

  const failures = []
  const offline = new Set(WORKSPACE_TOOLS)
  let evicted = true
  await app.call('app', { op: 'evict' }).catch((e) => {
    if (e.code !== 'unsupported' && e.code !== 'bad_args') throw e
    evicted = false
  })
  if (evicted) await app.call('app', { op: 'clock', ms: 10 * 60 * 1000 }).catch(() => {})

  for (const name of names) {
    const spec = MATRIX[name]
    if (spec.needsFakeApi) continue
    if (spec.dialog) await app.call('answer', { dialog: 'confirm', value: spec.dialog }).catch(() => {})
    const reply = await app.call('mcp', { tool: name, args: spec.args }, { timeoutMs: 60000 }).catch((e) => ({ ok: false, error: `${e.code}: ${e.message}`, bridgeError: true }))
    if (reply.bridgeError) {
      if (spec.guarded && reply.error.startsWith('forbidden')) continue
      failures.push(`${name}: bridge ${reply.error}`)
      continue
    }
    failures.push(...checkShape(name, reply, spec))
    if (evicted && offline.has(name) && reply.error === 'page offline') failures.push(`${name}: workspace tool answered offline after evict`)
    if (spec.cleanup === 'todo_done' && reply.ok && reply.item?.id) await app.call('mcp', { tool: 'todo_done', args: { id: reply.item.id } }).catch(() => {})
  }
  expect(failures).toEqual([])
}
