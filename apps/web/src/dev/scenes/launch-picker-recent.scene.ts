import { i18n } from '../../i18n'
import launcherV117 from '../../features/workspace/i18n/launcher-v117'
import { ONLY_SYSTEM } from './accountsData'
import { framed, waitFor } from './helpers'
import { defineScene } from './types'

export default defineScene({
  id: 'launch-picker-recent',
  title: 'LaunchPicker, Last used row with Enter, always-on menu, name field',
  covers: ['features/workspace/components/LaunchPicker', 'features/workspace/components/LaunchRecentRow', 'features/workspace/components/LaunchNameField'],
  desktop: { accountsList: ONLY_SYSTEM },
  setup: async ({ pinia }) => {
    i18n.global.mergeLocaleMessage('en', launcherV117.en)
    i18n.global.mergeLocaleMessage('vi', launcherV117.vi)
    const [{ useWorkspaceStore }, { useAccountsStore }, { default: LaunchPicker }] = await Promise.all([
      import('../../features/workspace/stores/workspace'),
      import('@features/accounts'),
      import('../../features/workspace/components/LaunchPicker.vue'),
    ])
    await useAccountsStore(pinia).load()
    const workspace = useWorkspaceStore(pinia)
    workspace.preset = 'claude'
    workspace.recentDirs = ['F:/work/orrery', 'F:/work/launcher', 'F:/work/web/site']
    return framed(LaunchPicker, 'mx-auto max-w-md p-4')
  },
  play: async (root) => {
    await waitFor(() => root.querySelectorAll('[data-launch-more]').length >= 2)
    const input = root.querySelector<HTMLInputElement>('[data-launch-name]')
    if (input) {
      input.value = 'quota-fix'
      input.dispatchEvent(new Event('input', { bubbles: true }))
    }
    root.querySelectorAll<HTMLElement>('[data-launch-more]')[1]?.click()
    await new Promise((r) => setTimeout(r, 250))
  },
})
