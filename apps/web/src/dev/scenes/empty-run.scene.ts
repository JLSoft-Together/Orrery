import { defineComponent, h } from 'vue'
import { waitFor } from './helpers'
import { defineScene } from './types'

export default defineScene({
  id: 'empty-run',
  title: 'Run pane with no runnable project, Detect again button',
  covers: ['features/run/components/RunPane'],
  desktop: {
    runDetect: { root: 'F:\\work\\demo', projects: [] },
    runConfigs: [],
  },
  setup: async () => {
    const [{ RunPane }, { default: v117 }, { i18n }] = await Promise.all([import('@features/run'), import('../../features/settings/i18n/settings-v117'), import('../../i18n')])
    i18n.global.mergeLocaleMessage('en', v117.en)
    i18n.global.mergeLocaleMessage('vi', v117.vi)
    return defineComponent({ render: () => h('div', { class: 'mx-auto flex h-[420px] max-w-xl flex-col border border-line' }, [h(RunPane, { root: 'F:\\work\\demo' })]) })
  },
  play: async (root) => {
    await waitFor(() => !!root.querySelector('[data-run-empty-redetect]'))
  },
})
