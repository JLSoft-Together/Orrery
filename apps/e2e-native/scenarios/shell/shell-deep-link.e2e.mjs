export const meta = { id: 'shell-deep-link', group: 'shell', gate: 'G3', platforms: ['win', 'mac'], budgetMs: 20000 }

export async function run({ app, expect, skip }) {
  await app.window('minimize')
  const r = await app.call('app', { op: 'open-link', url: 'agent-monitor://focus?k=a&t=b' }).catch((e) => (e.code === 'unsupported' || e.code === 'bad_args' ? skip(`app open-link: ${e.code}`) : Promise.reject(e)))
  expect(r).toEqual({})
  await app.waitFor({ idle: 300 })
  const t = await app.tree()
  const root = Array.isArray(t) ? t[0] : t
  expect(root.visible).not.toBe(false)
  const bad = await app.call('app', { op: 'open-link', url: 'https://example.com/x' }).then(() => null, (e) => e)
  expect(bad === null || bad.code === 'bad_args' || bad.code === 'forbidden').toBe(true)
}
