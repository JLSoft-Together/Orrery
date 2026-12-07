import { defineComponent, h } from 'vue'
import { THREE_CLAUDE } from './accountsData'
import { clickSel, waitFor } from './helpers'
import { defineScene } from './types'

const iso = (offsetMs: number): string => new Date(Date.now() + offsetMs).toISOString()
const HOUR = 3_600_000

export default defineScene({
  id: 'quota-bar',
  title: 'Quota bar 85 percent, popover open',
  covers: ['features/next/components/NextQuotaBar', 'features/next/lib', 'features/quota', 'features/accounts'],
  desktop: { accountsList: THREE_CLAUDE },
  setup: async ({ pinia }) => {
    const [{ useAccountsStore }, { default: NextQuotaBar }, { useExtrasStore }] = await Promise.all([
      import('@features/accounts'),
      import('../../features/next/components/NextQuotaBar.vue'),
      import('../../core/stores/extras'),
    ])
    const extras = useExtrasStore(pinia)
    const five = (pct: number, at: number) => ({ usedPct: pct, resetsAt: iso(at) })
    extras.limits = {
      updatedAt: iso(-60_000),
      fiveHour: five(85, 2 * HOUR),
      sevenDay: five(41, 72 * HOUR),
      byHome: {
        system: { updatedAt: iso(-60_000), fiveHour: five(85, 2 * HOUR), sevenDay: five(41, 72 * HOUR) },
        'acc-work': { updatedAt: iso(-60_000), fiveHour: five(18, 1.5 * HOUR), sevenDay: five(9, 96 * HOUR) },
      },
    }
    extras.codexLimits = { updatedAt: iso(-60_000), fiveHour: five(12, 4 * HOUR) }
    void useAccountsStore(pinia).load()
    return defineComponent({ render: () => h('div', { class: 'flex min-h-screen flex-col justify-end' }, [h(NextQuotaBar)]) })
  },
  play: async (root) => {
    await waitFor(() => !!root.querySelector('[data-quota-agent="claude"]'))
    await clickSel(root, '[data-quota-agent="claude"]')
    await waitFor(() => !!root.querySelector('[data-quota-popover]'))
  },
})
