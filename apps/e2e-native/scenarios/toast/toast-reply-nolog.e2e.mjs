import { firstToastId, needPanes, needSeed, paneText, softSkip, waitUntil } from '../../fixtures/bridge.mjs'

export const meta = { id: 'toast-reply-nolog', group: 'toast', gate: 'G4', platforms: ['win', 'mac'], budgetMs: 45000, blocked: { mac: 'needs a waiting agent pane (seed workspace waiting is unsupported) and the mac bridge has no toast-reply command' } }

const SLICES = ['notify', 'toasts', 'inbox', 'shell']

export async function run({ app, expect, skip }) {
  const workspace = await needSeed(app, skip, 'workspace', { waiting: true })
  const [paneId] = needPanes(workspace, skip)
  const id = await firstToastId(app)
  if (!id) skip('no toast for waiting pane')
  const canary = `CANARY-${Date.now()}-sk-notasecret`
  const r = await app.call('toast-reply', { id, text: canary }).catch(softSkip(skip, 'toast-reply'))
  expect(r.accepted).toBe(true)
  const typed = await waitUntil(async () => (await paneText(app, paneId)).includes(canary), 8000)
  expect(typed).toBe(true)

  const log = await app.notifyLog().catch(softSkip(skip, 'notify-log'))
  expect(JSON.stringify(log).includes(canary)).toBe(false)
  for (const slice of SLICES) {
    const dump = await app.vm(slice).catch((e) => (e.code === 'unsupported' || e.code === 'bad_args' || e.code === 'not_found' ? null : Promise.reject(e)))
    if (dump !== null) expect(JSON.stringify(dump).includes(canary)).toBe(false)
  }
}
