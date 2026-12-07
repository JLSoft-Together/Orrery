import { defineComponent, h } from 'vue'
import { NOW } from './helpers'
import { defineScene } from './types'

const PERMISSION = ['Bash command', '', '  npm run typecheck', '', ' Do you want to proceed?', ' ❯ 1. Yes', '   2. Yes, and don\'t ask again for npm run commands', '   3. No, and tell Claude what to do differently (esc)', '', ' Esc to cancel']

export default defineScene({
  id: 'inbox-answer',
  title: 'Inbox rows with answer buttons and typed answer',
  covers: ['features/click-menu/components/InboxPanel', 'features/click-menu/components/InboxAnswer', 'features/click-menu/components/InboxChip'],
  setup: async ({ pinia }) => {
    const [{ useWorkspaceStore }, { useTerminalsStore }, { useMenuQueueStore }, { parseTermMenu }, { default: InboxPanel }, { default: InboxChip }, { default: v117 }, { i18n }] = await Promise.all([
      import('../../features/workspace/stores/workspace'),
      import('../../core/stores/terminals'),
      import('../../features/click-menu/stores/menuQueue'),
      import('../../features/click-menu/lib/termMenu'),
      import('../../features/click-menu/components/InboxPanel.vue'),
      import('../../features/click-menu/components/InboxChip.vue'),
      import('../../features/click-menu/i18n/click-menu-v117'),
      import('../../i18n'),
    ])
    i18n.global.mergeLocaleMessage('en', v117.en)
    i18n.global.mergeLocaleMessage('vi', v117.vi)
    const workspace = useWorkspaceStore(pinia)
    const queue = useMenuQueueStore(pinia)
    const menu = parseTermMenu(PERMISSION, { x: 0, y: 7 })
    workspace.panes.splice(
      0,
      workspace.panes.length,
      { key: 'p1', preset: 'claude', state: 'running', cwd: 'F:/work/orrery', terminalId: 'term-1', title: 'orrery' },
      { key: 'p2', preset: 'claude', state: 'running', cwd: 'F:/work/api-gateway', terminalId: 'term-2', title: 'api-gateway', attention: 'waiting' },
    )
    const terms = useTerminalsStore(pinia)
    for (const [id, title, cwd] of [['term-1', 'orrery', 'F:/work/orrery'], ['term-2', 'api-gateway', 'F:/work/api-gateway']] as const) {
      terms.upsert({ id, title, status: 'waiting', cwd, provider: 'claude', startedAt: new Date(NOW - 600_000).toISOString(), statusSince: new Date(NOW - 90_000).toISOString() } as never)
    }
    if (menu) queue.report('p1', { menu, question: 'Allow Bash: npm run typecheck?' }, NOW - 120_000)
    const anchor = { left: 0, right: 520, top: 40, bottom: 60, width: 520, height: 20, x: 0, y: 40, toJSON: () => ({}) } as DOMRect
    return defineComponent({
      setup: () => () => h('div', { class: 'p-4' }, [h('div', { class: 'flex justify-end' }, [h(InboxChip)]), h(InboxPanel, { anchor })]),
    })
  },
})
