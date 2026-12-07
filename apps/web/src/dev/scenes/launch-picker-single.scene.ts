import { ONLY_SYSTEM } from './accountsData'
import { framed, waitFor } from './helpers'
import { defineScene } from './types'

export default defineScene({
  id: 'launch-picker-single',
  title: 'LaunchPicker, agent claude, 1 account (account row hidden)',
  covers: ['features/workspace/components/LaunchPicker', 'features/workspace/components/LaunchAccountRow'],
  desktop: { accountsList: ONLY_SYSTEM },
  setup: async ({ pinia }) => {
    const [{ useAccountsStore }, { useWorkspaceStore }, { default: LaunchPicker }] = await Promise.all([
      import('@features/accounts'),
      import('../../features/workspace/stores/workspace'),
      import('../../features/workspace/components/LaunchPicker.vue'),
    ])
    await useAccountsStore(pinia).load()
    useWorkspaceStore(pinia).preset = 'claude'
    return framed(LaunchPicker, 'mx-auto max-w-md p-4')
  },
  play: async (root) => {
    await waitFor(() => !!root.querySelector('[data-launch-agent]'))
    await new Promise((r) => setTimeout(r, 200))
  },
})
