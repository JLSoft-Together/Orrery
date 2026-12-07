import { defineComponent, h } from 'vue'
import { clickSel, waitFor } from './helpers'
import { defineScene } from './types'

const iso = (offsetMs: number): string => new Date(Date.now() + offsetMs).toISOString()

export default defineScene({
  id: 'cli-version-chip',
  title: 'Footer chip for a CLI that differs from the verified version, popover open',
  covers: ['features/next/components/CliVersionChip', 'features/next/lib/cliVersion', 'features/next/stores/cliVersions', 'features/next/i18n'],
  desktop: { cliVersions: { claude: '2.1.332', codex: '0.169.0' } },
  setup: async ({ pinia }) => {
    const [{ default: NextQuotaBar }, { useExtrasStore }, { i18n }, { default: v117 }] = await Promise.all([
      import('../../features/next/components/NextQuotaBar.vue'),
      import('../../core/stores/extras'),
      import('../../i18n'),
      import('../../features/next/i18n/next-v117'),
    ])
    i18n.global.mergeLocaleMessage('en', v117.en)
    i18n.global.mergeLocaleMessage('vi', v117.vi)
    useExtrasStore(pinia).limits = { updatedAt: iso(-60_000), fiveHour: { usedPct: 31, resetsAt: iso(3_600_000) }, sevenDay: { usedPct: 12 } }
    return defineComponent({ render: () => h('div', { class: 'flex min-h-screen flex-col justify-end' }, [h(NextQuotaBar)]) })
  },
  play: async (root) => {
    await waitFor(() => !!root.querySelector('[data-cli-chip]'))
    await clickSel(root, '[data-cli-chip]')
    await waitFor(() => !!root.querySelector('[data-cli-popover]'))
  },
})
