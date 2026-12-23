import { needPanes, needSeed, paneText, softSkip, waitUntil } from '../../fixtures/bridge.mjs'
import { startFakeTelegram, STRANGER } from '../../fixtures/telegram.mjs'

export const meta = { id: 'telegram-send-button', group: 'telegram', gate: 'G4', platforms: ['win', 'mac'], budgetMs: 60000, blocked: { mac: 'needs a waiting agent pane (seed workspace waiting is unsupported); the scenario buttons use {text,value} while the tool takes {label,value}' } }

export async function run({ app, expect, skip }) {
  const fake = await startFakeTelegram()
  try {
    const workspace = await needSeed(app, skip, 'workspace', { waiting: true })
    const [paneId] = needPanes(workspace, skip)
    await needSeed(app, skip, 'telegram', { api: fake.url, token: fake.token, pairedChatId: fake.pairedChatId })
    const value = `e2e-button-${Date.now()}`
    const sending = app.call('mcp', { tool: 'telegram_send', args: { text: 'pick one', buttons: [[{ text: 'Go', value }]] } }, { timeoutMs: 30000 }).catch(softSkip(skip, 'mcp bridge'))
    const sent = await fake.waitSent((s) => s.text === 'pick one', 10000)
    expect(sent === null).toBe(false)
    expect(sent.buttons.length).toBe(1)
    const data = sent.buttons[0].callback_data
    expect(typeof data).toBe('string')

    const before = await paneText(app, paneId)
    expect(before.includes(value)).toBe(false)
    fake.callback(data, { from: STRANGER, messageId: sent.messageId })
    await new Promise((r) => setTimeout(r, 1500))
    expect((await paneText(app, paneId)).includes(value)).toBe(false)

    fake.callback(data, { messageId: sent.messageId })
    const typed = await waitUntil(async () => {
      const t = await paneText(app, paneId)
      return t.includes(value) ? t : null
    }, 15000)
    expect(typed === null).toBe(false)
    expect(fake.state.answered.length).toBeGreaterThan(0)
    await sending
  } finally {
    await fake.close()
  }
}
