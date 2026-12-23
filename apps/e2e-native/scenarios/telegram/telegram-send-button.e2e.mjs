import { needPanes, needSeed, pairTelegram, paneText, routeTopic, softSkip, waitUntil, flatText } from '../../fixtures/bridge.mjs'
import { STRANGER } from '../../fixtures/telegram.mjs'

export const meta = { id: 'telegram-send-button', group: 'telegram', gate: 'G4', platforms: ['win', 'mac'], budgetMs: 60000, telegram: true }

export async function run({ app, expect, skip, telegram: fake }) {
  const workspace = await needSeed(app, skip, 'workspace', { waiting: true })
  const [paneId] = needPanes(workspace, skip)
  await pairTelegram(app, skip, fake)
  const { agent } = workspace
  if (agent) await routeTopic(app, skip, fake, agent)
  const caller = agent ? { e2ePane: agent.hubPane, e2eCwd: agent.cwd } : {}
  const value = `e2e-button-${Date.now()}`
  const sending = app.call('mcp', { tool: 'telegram_send', args: { text: 'pick one', buttons: [{ label: 'Go', value }], ...caller } }, { timeoutMs: 30000 }).catch(softSkip(skip, 'mcp bridge'))
  const sent = await fake.waitSent((s) => s.text.endsWith('\npick one'), 10000)
  expect(sent === null).toBe(false)
  expect(sent.buttons.length).toBe(1)
  const data = sent.buttons[0].callback_data
  expect(typeof data).toBe('string')

  const before = await paneText(app, paneId)
  expect(flatText(before).includes(value)).toBe(false)
  fake.callback(data, { from: STRANGER, messageId: sent.messageId })
  await new Promise((r) => setTimeout(r, 1500))
  expect(flatText(await paneText(app, paneId)).includes(value)).toBe(false)

  fake.callback(data, { messageId: sent.messageId })
  const typed = await waitUntil(async () => {
    const t = await paneText(app, paneId)
    return flatText(t).includes(`you said: ${value}`) ? t : null
  }, 15000)
  expect(typed === null).toBe(false)
  expect(fake.state.answered.length).toBeGreaterThan(0)
  await sending
}
