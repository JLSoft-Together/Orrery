import { THREE_CLAUDE } from './accountsData'
import { framed, waitFor } from './helpers'
import { defineScene } from './types'

export default defineScene({
  id: 'accounts-page',
  title: 'Settings Accounts, 3 Claude accounts',
  covers: ['features/accounts'],
  desktop: { accountsList: THREE_CLAUDE },
  setup: async ({ pinia }) => {
    const { PageAccounts, useAccountsStore } = await import('@features/accounts')
    useAccountsStore(pinia).setLimits('claude', {
      system: { usedPct: 62, resetsAt: Date.now() + 3 * 3_600_000 },
      'acc-work': { usedPct: 18, resetsAt: Date.now() + 90 * 60_000 },
    })
    return framed(PageAccounts)
  },
  play: async (root) => {
    await waitFor(() => !!root.querySelector('[data-accounts-group]') && !root.querySelector('[data-accounts-loading]'))
  },
})
