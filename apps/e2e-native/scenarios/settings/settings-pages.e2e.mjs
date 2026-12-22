export const meta = { id: 'settings-pages', group: 'settings', gate: 'G10', platforms: ['mac'], budgetMs: 30000 }

const PAGES = ['general', 'appearance', 'terminal', 'agents', 'notify', 'connect', 'shortcuts', 'about']

export async function run({ app, expect }) {
  await app.key('Cmd+,')
  await app.waitFor({ id: 'kit.row.settings-page-general', visible: true })
  expect(await app.exists('kit.row.settings-back')).toBe(true)
  for (const id of PAGES) {
    await app.click(`kit.row.settings-page-${id}`)
    await app.waitFor({ id: 'kit.text.settings-title', visible: true })
  }
  await app.click('kit.row.settings-page-appearance')
  await app.waitFor({ id: 'kit.button.settings-advanced-appearance', count: 1 })
  await app.scroll('kit.text.settings-title', { to: 'kit.button.settings-advanced-appearance' })
  await app.waitFor({ id: 'kit.button.settings-advanced-appearance', visible: true })
  await app.click('kit.button.settings-advanced-appearance')
  await app.waitFor({ id: 'kit.switch.settings-stars', count: 1 })
  await app.key('Escape')
  await app.waitFor({ id: 'kit.row.settings-page-general', hidden: true })
  await app.key('Cmd+,')
  await app.waitFor({ id: 'kit.row.settings-back', visible: true })
  await app.click('kit.row.settings-back')
  await app.waitFor({ id: 'kit.row.settings-back', hidden: true })
}
