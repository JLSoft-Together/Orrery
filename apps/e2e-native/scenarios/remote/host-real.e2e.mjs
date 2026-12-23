import { needPanes, needSeed, paneIds, paneText, softSkip, waitUntil } from '../../fixtures/bridge.mjs'
import { connectPhone } from '../../fixtures/phone.mjs'

export const meta = { id: 'remote-host-real', group: 'remote', gate: 'G3', platforms: ['win', 'mac'], budgetMs: 90000, blocked: { mac: 'seed phone is unsupported: host-core pairs with Noise over LAN or relay, the phone fixture speaks plain JSON over a token WebSocket' } }

export async function run({ app, expect, skip }) {
  const workspace = await needSeed(app, skip, 'workspace')
  const [paneId] = needPanes(workspace, skip)
  const link = await needSeed(app, skip, 'phone', { role: 'full' })
  expect(typeof link.relayUrl).toBe('string')
  expect(new URL(link.relayUrl).hostname).toMatch(/^(127\.0\.0\.1|localhost|\[::1\])$/)

  const phone = await connectPhone({ url: link.relayUrl, token: link.token, role: 'full' })
  try {
    const hello = await phone.connect()
    expect(hello.ok).toBe(true)
    expect(hello.control).not.toBe(false)
    expect(typeof hello.machine).toBe('string')
    await phone.waitType('ws.snapshot', 8000)
    expect(Array.isArray(phone.snapshot.tabs)).toBe(true)

    await app.window('hide')
    const afterHide = await phone.wsGet()
    expect(afterHide.ok).toBe(true)
    const snap = await waitUntil(() => phone.snapshot, 3000)
    expect(Array.isArray(snap.tabs)).toBe(true)

    const rev = phone.rev
    await app.seed('workspace', { addPane: true })
    const patch = await phone.waitEvent((m) => m.t === 'ws.patch' || (m.t === 'ws.snapshot' && m.rev !== rev), 8000)
    expect(patch.rev === undefined || patch.rev !== rev).toBe(true)

    const waiting = await app.seed('workspace', { menu: 'permission' }).catch(softSkip(skip, 'seed workspace menu'))
    const push = await phone.waitEvent((m) => m.t === 'push' || m.t === 'push.choice', 8000)
    const labels = push.choices ?? push.labels ?? []
    expect(labels.length).toBe(3)
    expect(JSON.stringify(push)).not.toContain('sk-')

    const target = paneIds(waiting)[0] ?? paneId
    const before = await paneText(app, target)
    const answered = await phone.menu(push.paneKey ?? target, push.sig, 0)
    expect(answered.ok).toBe(true)
    const after = await waitUntil(async () => {
      const t = await paneText(app, target)
      return t !== before ? t : null
    }, 5000)
    expect(after === null).toBe(false)
  } finally {
    phone.close()
    await app.window('show').catch(() => {})
  }
}
