export const meta = { id: 'sample-disabled-click', group: 'sample', gate: 'G2', platforms: ['win', 'mac'], budgetMs: 10000 }

export async function run({ app, expect }) {
  const err = await app.click('toolbar.disabled').then(() => null, (e) => e)
  expect(err.code).toBe('disabled')
  const shot = await app.screenshot('disabled')
  expect(shot.path).toContain('disabled')
}
