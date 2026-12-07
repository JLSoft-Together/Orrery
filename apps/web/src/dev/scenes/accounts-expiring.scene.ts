import { i18n } from '../../i18n'
import accountsV117 from '../../features/accounts/i18n/accounts-v117'
import { account } from './accountsData'
import { framed, waitFor } from './helpers'
import { defineScene } from './types'

const inHours = (n: number): number => Date.now() + n * 3_600_000 + 20 * 60_000

const EXPIRING = {
  claude: {
    pick: 'system',
    list: [
      { ...account('system', 'a.dev@gmail.com', 'max', true), loginExpiresAt: inHours(5) },
      { ...account('acc-work', 'b.work@company.vn', 'pro', true), loginExpiresAt: Date.now() + 40 * 60_000 },
      { ...account('acc-far', 'c.far@gmail.com', 'pro', true), loginExpiresAt: inHours(72) },
      account('acc-none', 'd.none@gmail.com', 'pro', true),
    ],
  },
  codex: { pick: 'system', list: [account('system', 'a.dev@gmail.com', 'plus', true)] },
}

export default defineScene({
  id: 'accounts-expiring',
  title: 'Settings Accounts, login expiring chips',
  covers: ['features/accounts'],
  desktop: { accountsList: EXPIRING },
  setup: async () => {
    i18n.global.mergeLocaleMessage('en', accountsV117.en)
    i18n.global.mergeLocaleMessage('vi', accountsV117.vi)
    const { PageAccounts } = await import('@features/accounts')
    return framed(PageAccounts)
  },
  play: async (root) => {
    await waitFor(() => !!root.querySelector('[data-account-expiry]') && !root.querySelector('[data-accounts-loading]'))
  },
})
