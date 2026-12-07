import { defineComponent, h } from 'vue'
import type { TerminalSession } from '@ccm/shared'
import { NOW } from './helpers'
import { defineScene } from './types'

const CWD = 'F:/work/demo'
let restore: (() => void) | null = null
const ROWS = [
  { key: 'pane-1', status: 'working', diff: { files: 3, insertions: 86, deletions: 12 } },
  { key: 'pane-2', status: 'waiting', waitingFor: 'permission prompt' },
  { key: 'pane-3', status: 'idle' },
  { key: 'pane-4', status: 'error' },
] as const

export default defineScene({
  id: 'pane-header-states',
  title: 'Pane headers: working with +N -M chip, waiting with amber frame and question, idle, failed, plus a shell pane',
  covers: ['features/workspace/components/term', 'features/workspace/components/TermPane', 'features/workspace/lib/paneMenu', 'features/workspace/composables/term'],
  setup: async ({ pinia }) => {
    const [{ useWorkspaceStore }, { useTerminalsStore }, { default: WorkspaceView }] = await Promise.all([
      import('../../features/workspace/stores/workspace'),
      import('../../core/stores/terminals'),
      import('../../features/workspace/components/WorkspaceView.vue'),
    ])
    const workspace = useWorkspaceStore(pinia)
    const terminals = useTerminalsStore(pinia)
    const agents = ROWS.map((r, i) => ({ key: r.key, preset: 'claude' as const, state: 'running' as const, cwd: CWD, project: CWD, terminalId: `term-${i + 1}`, agentSessionId: `sess-${i + 1}` }))
    workspace.panes.splice(0, workspace.panes.length, ...agents, { key: 'pane-5', preset: 'shell', state: 'running', cwd: CWD, project: CWD })
    ROWS.forEach((r, i) => {
      terminals.upsert({
        id: `term-${i + 1}`,
        title: `session ${i + 1}`,
        status: r.status,
        cwd: CWD,
        provider: 'claude',
        startedAt: new Date(NOW - 600_000).toISOString(),
        statusSince: new Date(NOW - 90_000).toISOString(),
        ...('waitingFor' in r ? { waitingFor: r.waitingFor } : {}),
        ...('diff' in r ? { diff: r.diff } : {}),
      } as TerminalSession)
    })
    const keys = ['pane-1', 'pane-2', 'pane-3', 'pane-4', 'pane-5']
    const leaf = (pane: string) => ({ pane })
    workspace.tabs.splice(0, workspace.tabs.length, {
      key: 'tab-1',
      project: CWD,
      focus: 'pane-2',
      root: {
        dir: 'row',
        ratio: 0.5,
        a: { dir: 'col', ratio: 0.5, a: leaf(keys[0]!), b: leaf(keys[1]!) },
        b: { dir: 'col', ratio: 0.33, a: leaf(keys[2]!), b: { dir: 'col', ratio: 0.5, a: leaf(keys[3]!), b: leaf(keys[4]!) } },
      },
    })
    workspace.activate('pane-2')
    restore = () => workspace.panes.forEach((p) => workspace.update(p.key, { state: 'running' }))
    return defineComponent({ setup: () => () => h('div', { style: 'height:640px' }, [h(WorkspaceView, { visible: true })]) })
  },
  play: async () => {
    await new Promise((r) => setTimeout(r, 1500))
    restore?.()
    document.querySelector<HTMLElement>('[data-stage-seg] button:last-of-type')?.click()
    await new Promise((r) => setTimeout(r, 1200))
    await new Promise((r) => setTimeout(r, 800))
  },
})
