import { defineComponent, h } from 'vue'
import { defineScene } from './types'

export default defineScene({
  id: 'galaxy-idle',
  title: 'Galaxy sky with 8 panels and 2 terminal wells, idle',
  covers: ['style.css', 'core/stores/settings'],
  setup: async () => {
    const { useSettingsStore } = await import('../../core/stores/settings')
    return defineComponent({
      setup() {
        useSettingsStore()
        return () =>
          h('div', { class: 'grid grid-cols-4 gap-3 p-4' }, [
            ...Array.from({ length: 8 }, (_, i) => h('div', { class: 'ccm-panel h-40 rounded-lg p-3 text-sm text-ink' }, `panel ${i + 1}`)),
            ...Array.from({ length: 2 }, (_, i) => h('div', { class: 'ccm-sky-well col-span-2 h-40 rounded-lg p-3 text-sm text-ink' }, `terminal ${i + 1}`)),
          ])
      },
    })
  },
})
