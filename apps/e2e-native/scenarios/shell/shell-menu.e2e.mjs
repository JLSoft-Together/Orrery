export const meta = { id: 'shell-menu', group: 'shell', gate: 'G3', platforms: ['mac'], budgetMs: 20000 }

export async function run({ app, expect, skip }) {
  const r = await app.call('menu', { path: ['Help', 'Orrery Help'] }).catch((e) => (e.code === 'unsupported' ? skip('menu unsupported') : Promise.reject(e)))
  expect(r).toEqual({})
  await app.window('show')
  const bad = await app.call('menu', { path: ['No', 'Such', 'Item'] }).then(() => null, (e) => e)
  expect(bad.code).toBe('not_found')
}
