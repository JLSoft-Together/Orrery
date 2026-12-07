import { THREE_CLAUDE } from './accountsData'
import { framed, waitFor } from './helpers'
import { defineScene } from './types'

export default defineScene({
  id: 'launch-picker',
  title: 'LaunchPicker, agent claude, 3 accounts (row with Auto)',
  covers: ['features/workspace/components/LaunchPicker', 'features/workspace/components/LaunchAccountRow', 'features/workspace/lib/paneAccount'],
  desktop: { accountsList: THREE_CLAUDE },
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
    await waitFor(() => !!root.querySelector('[data-launch-account-row]'))
  },
})
