export const meta = { id: 'smoke-notify-answer', group: 'smoke', gate: 'G2', platforms: ['win', 'mac'], budgetMs: 20000 }

export async function run({ app, expect, skip }) {
  const log = await app.notifyLog().catch((e) => (e.code === 'unsupported' ? skip('notify-log unsupported') : Promise.reject(e)))
  expect(Array.isArray(log)).toBe(true)
  const r = await app.call('answer', { dialog: 'confirm', value: 'ok' })
  expect(r.pending).toBeGreaterThan(0)
}
