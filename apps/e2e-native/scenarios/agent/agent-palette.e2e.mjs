export const meta = { id: 'agent-palette', group: 'agent', gate: 'G8', platforms: ['win', 'mac'], budgetMs: 30000, seed: 'monitor' }

export async function run({ app, expect, platform }) {
  const chord = platform === 'mac' ? 'Cmd+K' : 'Ctrl+K'
  await app.key(chord)
  await app.waitFor({ id: 'kit.input.palette', visible: true })
  expect(await app.exists('kit.list.palette')).toBe(true)
  expect(await app.count('kit.row.palette.*')).toBeGreaterThan(0)
  await app.type('zzzzqqqq', 'kit.input.palette')
  await app.waitFor({ id: 'kit.empty.palette', visible: true })
  expect(await app.count('kit.row.palette.*')).toBe(0)
  await app.key('Escape')
  await app.waitFor({ id: 'kit.input.palette', hidden: true })
  expect(await app.exists('kit.empty.palette')).toBe(false)
}
