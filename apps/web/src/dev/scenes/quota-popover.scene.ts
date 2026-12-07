import { defineComponent, h } from 'vue'
import { THREE_CLAUDE } from './accountsData'
import { clickSel, waitFor } from './helpers'
import { defineScene } from './types'

const iso = (offsetMs: number): string => new Date(Date.now() + offsetMs).toISOString()
const HOUR = 3_600_000
const MIN = 60_000

export default defineScene({
  id: 'quota-popover',
  title: 'Quota popover with cost today, burn rate and ETA per account',
  covers: ['features/next/components/NextQuotaBar', 'features/next/components/QuotaEtaLines', 'features/next/lib/quotaEta', 'features/next/stores', 'features/next/i18n'],
  desktop: { accountsList: THREE_CLAUDE },
  setup: async ({ pinia }) => {
    const [{ useAccountsStore }, { default: NextQuotaBar }, { useExtrasStore }, { useUsageStore }, { useAccountSamplesStore }, { i18n }, { default: v117 }] = await Promise.all([
      import('@features/accounts'),
      import('../../features/next/components/NextQuotaBar.vue'),
      import('../../core/stores/extras'),
      import('@features/usage'),
      import('../../features/next/stores/accountSamples'),
      import('../../i18n'),
      import('../../features/next/i18n/next-v117'),
    ])
    i18n.global.mergeLocaleMessage('en', v117.en)
    i18n.global.mergeLocaleMessage('vi', v117.vi)
    const extras = useExtrasStore(pinia)
    const five = (pct: number, at: number) => ({ usedPct: pct, resetsAt: iso(at) })
    extras.limits = {
      updatedAt: iso(-60_000),
      fiveHour: five(78, 4 * HOUR),
      sevenDay: five(31, 72 * HOUR),
      byHome: {
        system: { updatedAt: iso(-60_000), fiveHour: five(78, 4 * HOUR), sevenDay: five(41, 72 * HOUR) },
        'acc-work': { updatedAt: iso(-60_000), fiveHour: five(31, 3 * HOUR), sevenDay: five(9, 96 * HOUR) },
      },
    }
    const now = Date.now()
    useAccountSamplesStore(pinia).samples = {
      'claude:system:5h': [
        { at: now - 50 * MIN, pct: 69 },
        { at: now - 25 * MIN, pct: 74 },
        { at: now - 1000, pct: 78 },
      ],
    }
    useUsageStore(pinia).update([
      { key: 'k1', day: useUsageStore(pinia).today, model: 'claude-sonnet-4-5', project: 'F:/work/x', input: 1_400_000, output: 0, cacheWrite5m: 0, cacheWrite1h: 0, cacheRead: 0, messages: 12 },
    ] as never)
    void useAccountsStore(pinia).load()
    return defineComponent({ render: () => h('div', { class: 'flex min-h-screen flex-col justify-end' }, [h(NextQuotaBar)]) })
  },
  play: async (root) => {
    await waitFor(() => !!root.querySelector('[data-quota-agent="claude"]'))
    await clickSel(root, '[data-quota-agent="claude"]')
    await waitFor(() => !!root.querySelector('[data-quota-popover] [data-quota-burn]'))
  },
})
