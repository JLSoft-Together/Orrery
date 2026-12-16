export const meta = { id: 'settings-pages', group: 'settings', gate: 'G10', platforms: ['mac'], budgetMs: 30000 }

const PAGES = ['general', 'appearance', 'workspace', 'notify', 'about', 'shortcuts']

export async function run({ app, expect, skip }) {
  const first = await app.exists('kit.row.settings-page-general')
  if (!first) skip('settings window not open')
  for (const id of PAGES) {
    await app.click(`kit.row.settings-page-${id}`)
    await app.waitFor({ idle: 150 })
    expect(await app.exists('kit.empty.settings-locked')).toBe(false)
  }
  await app.click('kit.row.settings-page-remote')
  await app.waitFor({ idle: 150 })
  if (!(await app.exists('kit.empty.settings-locked'))) skip('remote page not locked in this env')
  await app.click('kit.button.settings-locked-open')
  await app.waitFor({ id: 'kit.empty.settings-locked', hidden: true })
}
