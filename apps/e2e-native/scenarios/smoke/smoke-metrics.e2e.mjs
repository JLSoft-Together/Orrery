export const meta = { id: 'smoke-metrics', group: 'smoke', gate: 'G2', platforms: ['win', 'mac'], budgetMs: 20000 }

export async function run({ app, expect }) {
  const m = await app.metrics(500)
  expect(m.rssPrivate).toBeGreaterThan(0)
  expect(m.threads).toBeGreaterThan(0)
  expect(m.handles).toBeGreaterThan(0)
  expect(typeof m.cpu).toBe('number')
  expect(typeof m.frames.p95).toBe('number')
}
