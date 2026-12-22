import { softSkip } from '../../fixtures/bridge.mjs'

export const meta = { id: 'mcp-open-pane', group: 'mcp', gate: 'G3', platforms: ['mac'], budgetMs: 60000 }

const tabs = (n) => [...(n.id?.startsWith('kit.tab.') ? [n] : []), ...(n.children ?? []).flatMap(tabs)]

export async function run({ app, expect, skip }) {
  const mcp = (tool, args = {}) => app.call('mcp', { tool, args }, { timeoutMs: 30000 })
  const until = Date.now() + 10000
  const ready = () => mcp('list_sessions').then(() => true, (e) => e.code !== 'unsupported')
  while (Date.now() < until && !(await ready())) await new Promise((r) => setTimeout(r, 300))
  await mcp('list_sessions').catch(softSkip(skip, 'mcp bridge'))

  const first = await mcp('open_session', { agent: 'shell' })
  const second = await mcp('open_session', { agent: 'shell' })
  expect(first.ok && second.ok).toBe(true)
  expect(typeof first.paneId === 'string' && first.paneId.length > 0).toBe(true)
  expect(typeof second.paneId === 'string' && second.paneId !== first.paneId).toBe(true)
  await new Promise((r) => setTimeout(r, 1000))
  const shown = tabs(await app.tree())
  expect(shown.length).toBe(2)
  expect(shown.every((t) => t.role === 'button' && t.label.length > 0)).toBe(true)
}
