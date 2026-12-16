export const meta = { id: 'shell-tray', group: 'shell', gate: 'G3', platforms: ['win', 'mac'], budgetMs: 20000 }

export async function run({ app, expect, skip }) {
  const read = await app.call('status-item', { op: 'read' }).catch((e) => (e.code === 'unsupported' ? skip('status-item unsupported') : Promise.reject(e)))
  expect(Array.isArray(read.items)).toBe(true)
  expect(read.items.length).toBeGreaterThan(0)
  expect(typeof read.title).toBe('string')
  const badge = read.badge
  expect(badge === null || badge === undefined || typeof badge === 'string' || typeof badge === 'number').toBe(true)
  await app.window('hide')
  const hidden = await app.call('status-item', { op: 'read' })
  expect(hidden.items.length).toBe(read.items.length)
  await app.window('show')
}
