export const meta = { id: 'smoke-vm-counts', group: 'smoke', gate: 'G2', platforms: ['win', 'mac'], budgetMs: 20000 }

export async function run({ app, expect, skip }) {
  const c = await app.vm('counts').catch((e) => (e.code === 'unsupported' ? skip('vm unsupported') : Promise.reject(e)))
  expect(typeof c.terminals).toBe('number')
  expect(typeof c.agents).toBe('number')
  expect(typeof c.page).toBe('string')
}
