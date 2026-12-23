import { needPanes, needSeed, pairTelegram, paneText, routeTopic, waitUntil, flatText } from '../../fixtures/bridge.mjs'
import { BOT } from '../../fixtures/telegram.mjs'

export const meta = { id: 'telegram-paired-submit', group: 'telegram', gate: 'G4', platforms: ['win', 'mac'], budgetMs: 45000, telegram: true }

export async function run({ app, expect, skip, telegram: fake }) {
  const workspace = await needSeed(app, skip, 'agent', { status: 'idle' })
  const [paneId] = needPanes(workspace, skip)
  await pairTelegram(app, skip, fake)
  await routeTopic(app, skip, fake, workspace.agent)
  const marker = `e2e-paired-${Date.now()}`
  fake.topicMessage(`@${BOT.username} ${marker}`)
  const text = await waitUntil(async () => {
    const t = await paneText(app, paneId)
    return flatText(t).includes(`you said: `) && flatText(t).includes(marker) ? t : null
  }, 15000)
  expect(text === null).toBe(false)
  expect(fake.state.calls).toContain('getUpdates')
}
