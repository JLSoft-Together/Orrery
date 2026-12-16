export const meta = { id: 'smoke-hello-tree', group: 'smoke', gate: 'G2', platforms: ['win', 'mac'], budgetMs: 20000 }

export async function run({ app, expect }) {
  expect(app.info.sandbox).toBe(true)
  expect(app.info.proto).toBe(1)
  const t = await app.tree()
  const kids = Array.isArray(t) ? t : t.children
  expect(Array.isArray(kids)).toBe(true)
  if (!Array.isArray(t)) expect(t.role).toBe('window')
}
