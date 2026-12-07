import { ONLY_SYSTEM } from './accountsData'
import { framed, waitFor } from './helpers'
import { defineScene } from './types'

export default defineScene({
  id: 'accounts-empty',
  title: 'Settings Accounts, only this machine',
  covers: ['features/accounts'],
  desktop: { accountsList: ONLY_SYSTEM },
  setup: async () => {
    const { PageAccounts } = await import('@features/accounts')
    return framed(PageAccounts)
  },
  play: async (root) => {
    await waitFor(() => !!root.querySelector('[data-accounts-group]') && !root.querySelector('[data-accounts-loading]'))
  },
})
