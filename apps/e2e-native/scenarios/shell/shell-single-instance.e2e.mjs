export const meta = { id: 'shell-single-instance', group: 'shell', gate: 'G3', platforms: ['win', 'mac'], budgetMs: 30000 }

export async function run({ app, expect, skip }) {
  const before = await app.vm('counts').catch((e) => (e.code === 'unsupported' ? skip('vm unsupported') : Promise.reject(e)))
  await app.window('minimize')
  await new Promise((r) => setTimeout(r, 3000))
  const r = await app.call('app', { op: 'second-instance', args: [] }).catch((e) => (e.code === 'unsupported' || e.code === 'bad_args' ? skip(`app second-instance: ${e.code}`) : Promise.reject(e)))
  expect(r.exited).toBe(true)
  expect(r.code).toBe(0)
  await app.waitFor({ idle: 300 })
  const after = await app.vm('counts')
  expect(after.terminals).toBe(before.terminals)
  const t = await app.tree()
  const root = Array.isArray(t) ? t[0] : t
  expect(root.visible).not.toBe(false)
}
