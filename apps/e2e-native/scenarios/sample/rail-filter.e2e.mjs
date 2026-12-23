export const meta = { id: 'sample-rail-filter', group: 'sample', gate: 'G2', platforms: ['win', 'mac'], budgetMs: 10000, seed: 'monitor', stubOnly: 'uses the stub node ids rail.row.* and rail.filter.input' }

export async function run({ app, expect }) {
  expect(await app.count('rail.row.*')).toBe(3)
  await app.click('rail.filter.input')
  await app.type('payments')
  await app.waitFor({ id: 'rail.row.s-2', hidden: true })
  expect(await app.count('rail.row.*')).toBe(2)
  expect(await app.text('rail.row.s-1')).toContain('payments')
}
