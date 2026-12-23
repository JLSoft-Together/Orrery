import { needPanes, needSeed, paneText, pairTelegram } from '../../fixtures/bridge.mjs'
import { BOT, STRANGER } from '../../fixtures/telegram.mjs'

export const meta = { id: 'telegram-unpaired-ignored', group: 'telegram', gate: 'G4', platforms: ['win', 'mac'], budgetMs: 45000, telegram: true }

export async function run({ app, expect, skip, telegram: fake }) {
  const workspace = await needSeed(app, skip, 'workspace')
  const [paneId] = needPanes(workspace, skip)
  await pairTelegram(app, skip, fake)
  await app.waitFor({ idle: 300 }, 10000)
  const before = await paneText(app, paneId)
  const marker = `e2e-stranger-${Date.now()}`
  const u = fake.strangerMessage(`@${BOT.username} ${marker}`)
  const polled = Date.now()
  while (Date.now() - polled < 6000 && !fake.state.updates.every((x) => x.update_id < u.update_id) && fake.state.calls.filter((c) => c === 'getUpdates').length < 3) {
    await new Promise((r) => setTimeout(r, 100))
  }
  await new Promise((r) => setTimeout(r, 1500))
  expect(fake.state.calls).toContain('getUpdates')
  const after = await paneText(app, paneId)
  expect(after.includes(marker)).toBe(false)
  expect(after).toBe(before)
  expect(fake.sentTo(STRANGER.id).length).toBe(0)
}
