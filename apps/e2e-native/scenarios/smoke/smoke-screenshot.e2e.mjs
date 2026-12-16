export const meta = { id: 'smoke-screenshot', group: 'smoke', gate: 'G2', platforms: ['win', 'mac'], budgetMs: 20000 }

export async function run({ app, expect }) {
  const shot = await app.screenshot('smoke-window')
  expect(shot.path).toContain('smoke-window')
  expect(shot.w).toBeGreaterThan(0)
  expect(shot.h).toBeGreaterThan(0)
}
