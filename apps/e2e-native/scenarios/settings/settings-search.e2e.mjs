export const meta = { id: 'settings-search', group: 'settings', gate: 'G10', platforms: ['mac'], budgetMs: 30000 }

export async function run({ app, expect, skip }) {
  if (!(await app.exists('kit.input.settings-search'))) skip('settings window not open')
  await app.click('kit.input.settings-search')
  await app.type('theme')
  await app.waitFor({ id: 'kit.row.set-hit-0', visible: true })
  expect(await app.count('kit.row.set-hit-*')).toBeGreaterThan(0)
  const label = await app.text('kit.row.set-hit-0')
  expect(label.length).toBeGreaterThan(0)
  await app.click('kit.row.set-hit-0')
  await app.waitFor({ id: 'kit.row.set-hit-0', hidden: true })
  await app.click('kit.input.settings-search')
  await app.type('zzzzqqqq')
  await app.waitFor({ idle: 200 })
  expect(await app.count('kit.row.set-hit-*')).toBe(0)
}
