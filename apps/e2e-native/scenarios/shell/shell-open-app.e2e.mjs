export const meta = { id: 'shell-open-app', group: 'shell', gate: 'G3', platforms: ['win', 'mac'], budgetMs: 20000 }

export async function run({ app, expect }) {
  expect(app.info.sandbox).toBe(true)
  expect(app.info.dataDir.length).toBeGreaterThan(0)
  await app.window('show')
  await app.waitFor({ idle: 300 })
  const t = await app.tree()
  const root = Array.isArray(t) ? t[0] : t
  expect(root.role).toBe('window')
  expect(root.visible).not.toBe(false)
  const c = await app.vm('counts')
  expect(typeof c.page).toBe('string')
  expect(c.terminals).toBeGreaterThan(-1)
}
