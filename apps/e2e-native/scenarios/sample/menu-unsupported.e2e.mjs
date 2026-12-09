export const meta = { id: 'sample-menu', group: 'sample', gate: 'G2', platforms: ['mac'], budgetMs: 10000 }

export async function run({ app }) {
  await app.call('menu', { path: 'File/New' })
}
