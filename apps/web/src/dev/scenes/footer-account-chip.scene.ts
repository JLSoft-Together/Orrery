import { defineComponent, h } from 'vue'
import { THREE_CLAUDE } from './accountsData'
import { clickSel, waitFor } from './helpers'
import { defineScene } from './types'

export default defineScene({
  id: 'footer-account-chip',
  title: 'Footer account chip, menu open',
  covers: ['features/accounts', 'features/workspace/components/WorkspaceFooter'],
  desktop: { accountsList: THREE_CLAUDE },
  setup: async ({ pinia }) => {
    const { FooterAccountChip, useAccountsStore } = await import('@features/accounts')
    useAccountsStore(pinia).setLimits('claude', {
      system: { usedPct: 84, resetsAt: Date.now() + 2 * 3_600_000 },
      'acc-work': { usedPct: 20, resetsAt: Date.now() + 90 * 60_000 },
    })
    return defineComponent({
      render: () =>
        h('div', { class: 'flex min-h-screen flex-col justify-end' }, [
          h('div', { class: 'flex h-7 items-center gap-1 border-t border-line bg-surface px-2 text-xs text-ink-muted' }, [h(FooterAccountChip)]),
        ]),
    })
  },
  play: async (root) => {
    await waitFor(() => !!root.querySelector('[data-ws-footer-account]'))
    await clickSel(root, '[data-ws-footer-account="claude"]')
    await waitFor(() => !!document.querySelector('[data-account-switch-menu]'))
  },
})
