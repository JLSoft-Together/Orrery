import { firstToastId, needPanes, needSeed, paneText, softSkip } from '../../fixtures/bridge.mjs'

export const meta = { id: 'toast-reply-closed', group: 'toast', gate: 'G4', platforms: ['win', 'mac'], budgetMs: 45000, blocked: { mac: 'needs a waiting agent pane (seed workspace waiting is unsupported) and the mac bridge has no toast-reply command' } }

export async function run({ app, expect, skip }) {
  const workspace = await needSeed(app, skip, 'workspace', { waiting: true, panes: 2 })
  const ids = needPanes(workspace, skip, 2)
  const id = await firstToastId(app)
  if (!id) skip('no toast for waiting pane')
  const other = ids[1]
  const otherBefore = await paneText(app, other)
  const marker = `e2e-closed-${Date.now()}`

  const closed = await app.call('toast-reply', { id, text: marker, op: 'close-pane' }).catch(softSkip(skip, 'toast-reply close-pane'))
  expect(closed.accepted).toBe(false)
  expect(closed.reason).toBe('pane-closed')
  const again = await app.call('toast-reply', { id, text: marker })
  expect(again.accepted).toBe(false)
  expect(again.reason).toBe('pane-closed')
  await new Promise((r) => setTimeout(r, 500))
  const otherAfter = await paneText(app, other)
  expect(otherAfter.includes(marker)).toBe(false)
  expect(otherAfter).toBe(otherBefore)
}
