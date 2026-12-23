import { flatText, paneText, softSkip, waitUntil } from '../../fixtures/bridge.mjs'

export const meta = { id: 'mcp-open-pane', group: 'mcp', gate: 'G3', platforms: ['mac'], budgetMs: 60000, agentInput: true }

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

  const text = async (paneId) => flatText(await paneText(app, paneId))
  const until2 = (paneId, needle) => waitUntil(async () => ((await text(paneId)).includes(needle) ? true : null), 15000)
  const times = (all, needle) => all.split(needle).length - 1

  const held = `e2e-held-${Date.now()}`
  const typed = await mcp('open_session', { agent: 'claude', prompt: held })
  expect(typed.ok).toBe(true)
  expect(await until2(typed.paneId, `❯ ${held}`)).toBe(true)
  await new Promise((r) => setTimeout(r, 2000))
  expect((await text(typed.paneId)).includes('you said:')).toBe(false)

  const sent = `e2e-sent-${Date.now()}`
  const submitted = await mcp('open_session', { agent: 'claude', prompt: sent, submit: true })
  expect(submitted.ok).toBe(true)
  expect(await until2(submitted.paneId, `you said: ${sent}`)).toBe(true)
  await new Promise((r) => setTimeout(r, 2000))
  const after = await text(submitted.paneId)
  expect(times(after, `you said: ${sent}`)).toBe(1)
  expect(times(after, sent)).toBe(1)

  const session = /session ([0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12})/.exec(after)?.[1]
  expect(typeof session).toBe('string')
  const before = tabs(await app.tree()).length
  const again = await mcp('open_session', { agent: 'claude', resume: session })
  expect(again.ok).toBe(true)
  expect(again.paneId).toBe(submitted.paneId)
  await new Promise((r) => setTimeout(r, 1000))
  expect(tabs(await app.tree()).length).toBe(before)
}
