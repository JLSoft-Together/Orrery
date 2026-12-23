import { firstToastId, needPanes, needSeed, paneText, softSkip, waitUntil } from '../../fixtures/bridge.mjs'

export const meta = { id: 'toast-reply', group: 'toast', gate: 'G4', platforms: ['win', 'mac'], budgetMs: 45000, blocked: { mac: 'needs a waiting agent pane (seed workspace waiting is unsupported) and the mac bridge has no toast-reply command' } }

export async function run({ app, expect, skip }) {
  const workspace = await needSeed(app, skip, 'workspace', { waiting: true })
  const [paneId] = needPanes(workspace, skip)
  const id = await firstToastId(app)
  if (!id) skip('no toast for waiting pane')
  const marker = `e2e-reply-${Date.now()}`
  const before = await paneText(app, paneId)
  await new Promise((r) => setTimeout(r, 500))
  expect(await paneText(app, paneId)).toBe(before)

  const r = await app.call('toast-reply', { id, text: marker }).catch(softSkip(skip, 'toast-reply'))
  expect(r.accepted).toBe(true)
  const text = await waitUntil(async () => {
    const t = await paneText(app, paneId)
    return t.includes(marker) ? t : null
  }, 8000)
  expect(text === null).toBe(false)
  if (r.paneId) expect(r.paneId).toBe(paneId)
}
