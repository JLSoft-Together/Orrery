import { defineComponent, h, onMounted } from 'vue'
import { clickSel, waitFor } from './helpers'
import { defineScene } from './types'

export default defineScene({
  id: 'settings-hidden',
  title: 'Settings nav, Remote and Devices locked with reasons',
  covers: ['features/settings/components/SettingsMenu', 'features/settings/components/SettingsLocked', 'features/settings/lib/pageLock'],
  desktop: {},
  setup: async ({ pinia }) => {
    const [{ default: SettingsMenu }, { useUiStore }, { default: v117 }, { i18n }] = await Promise.all([
      import('../../features/settings/components/SettingsMenu.vue'),
      import('../../core/stores/ui'),
      import('../../features/settings/i18n/settings-v117'),
      import('../../i18n'),
    ])
    i18n.global.mergeLocaleMessage('en', v117.en)
    i18n.global.mergeLocaleMessage('vi', v117.vi)
    const ui = useUiStore(pinia)
    return defineComponent({
      setup() {
        onMounted(() => {
          ui.settingsPage = 'remote'
          ui.settingsOpen = true
        })
        return () => h(SettingsMenu)
      },
    })
  },
  play: async (root) => {
    const doc = root.ownerDocument
    await waitFor(() => !!doc.querySelector('[data-settings-dialog]'))
    await clickSel(doc, '[data-settings-page="remote"]')
    await waitFor(() => !!doc.querySelector('[data-settings-locked]'))
  },
})
