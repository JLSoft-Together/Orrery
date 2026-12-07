import { defineComponent, h } from 'vue'
import { THREE_CLAUDE } from './accountsData'
import { clickSel, waitFor } from './helpers'
import { LIMITS_OK, seedClaudePane } from './paneSeed'
import { defineScene } from './types'

export default defineScene({
  id: 'pane-menu-busy',
  title: 'Pane menu, agent working (account rows disabled with reason)',
  covers: ['features/accounts', 'features/workspace/components/PaneMore', 'features/workspace/components/TermPane'],
  desktop: { accountsList: THREE_CLAUDE },
  setup: async ({ pinia }) => {
    const [{ usePaneAccount, useAccountsStore }, { useWorkspaceStore }, { default: PaneMore }] = await Promise.all([
      import('@features/accounts'),
      import('../../features/workspace/stores/workspace'),
      import('../../features/workspace/components/PaneMore.vue'),
    ])
    await useAccountsStore(pinia).load()
    await seedClaudePane(pinia, { status: 'working', limits: LIMITS_OK })
    const workspace = useWorkspaceStore(pinia)
    return defineComponent({
      setup() {
        const acct = usePaneAccount(() => workspace.panes[0])
        return () => h('div', { class: 'flex min-h-[420px] items-start justify-end p-4', 'data-pane-head': '' }, [h(PaneMore, { entries: acct.entries.value, label: 'More' })])
      },
    })
  },
  play: async (root) => {
    await clickSel(root, '[data-pane-more]')
    await waitFor(() => !!document.querySelector('[role="menu"]'))
  },
})
