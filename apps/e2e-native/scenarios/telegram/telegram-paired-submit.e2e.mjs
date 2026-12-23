import { needPanes, needSeed, paneText, waitUntil } from '../../fixtures/bridge.mjs'
import { BOT, startFakeTelegram } from '../../fixtures/telegram.mjs'

export const meta = { id: 'telegram-paired-submit', group: 'telegram', gate: 'G4', platforms: ['win', 'mac'], budgetMs: 45000, blocked: { mac: 'the app only submits from a routed group topic into a live agent session; the fixture sends a private chat and no agent runs in the sandbox' } }

export async function run({ app, expect, skip }) {
  const fake = await startFakeTelegram()
  try {
    const workspace = await needSeed(app, skip, 'workspace')
    const [paneId] = needPanes(workspace, skip)
    await needSeed(app, skip, 'telegram', { api: fake.url, token: fake.token, pairedChatId: fake.pairedChatId })
    const marker = `e2e-paired-${Date.now()}`
    fake.pairedMessage(`@${BOT.username} ${marker}`)
    const text = await waitUntil(async () => {
      const t = await paneText(app, paneId)
      return t.includes(marker) ? t : null
    }, 15000)
    expect(text === null).toBe(false)
    expect(fake.state.calls).toContain('getUpdates')
  } finally {
    await fake.close()
  }
}
