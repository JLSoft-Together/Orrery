export const meta = { id: 'sample-menu', group: 'sample', gate: 'G2', platforms: ['mac'], budgetMs: 10000, stubOnly: 'runner check of an unsupported command, the real menu is covered by shell-menu' }

export async function run({ app }) {
  await app.call('menu', { path: 'File/New' })
}
