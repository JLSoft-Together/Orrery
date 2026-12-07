import { defineComponent, h } from 'vue'
import { THREE_CLAUDE } from './accountsData'
import { clickSel, waitFor } from './helpers'
import { LIMITS_EXHAUSTED, LIMIT_HIT, seedClaudePane } from './paneSeed'
import { defineScene } from './types'

export default defineScene({
  id: 'limit-popover-none',
  title: 'Limit popover, no account left with quota',
  covers: ['features/agent-tools/components/LimitResumeChip', 'features/accounts'],
  desktop: { accountsList: THREE_CLAUDE },
  setup: async ({ pinia }) => {
    const [{ useAccountsStore }, { default: LimitResumeChip }] = await Promise.all([
      import('@features/accounts'),
      import('../../features/agent-tools/components/LimitResumeChip.vue'),
    ])
    await useAccountsStore(pinia).load()
    await seedClaudePane(pinia, { status: 'idle', limitHit: true, limits: LIMITS_EXHAUSTED })
    return defineComponent({
      render: () => h('div', { class: 'flex min-h-[460px] justify-end p-4' }, [h(LimitResumeChip, { paneKey: 'pane-1', hit: LIMIT_HIT })]),
    })
  },
  play: async (root) => {
    await clickSel(root, '[data-limit-resume]')
    await waitFor(() => !!document.querySelector('[data-limit-resume-pop]'))
  },
})
