import { defineComponent, h, type Component } from 'vue'
import type { Pinia } from 'pinia'

type Node = { pane: string } | { dir: 'row' | 'col'; ratio: number; a: Node; b: Node }

const even = (nodes: Node[], dir: 'row' | 'col'): Node => (nodes.length === 1 ? nodes[0]! : { dir, ratio: 1 / nodes.length, a: nodes[0]!, b: even(nodes.slice(1), dir) })

const PRESETS = ['claude', 'codex', 'shell'] as const

export const WORKSPACE_COVERS = [
  'features/workspace/components/WorkspaceView',
  'features/workspace/components/TermPane',
  'features/workspace/components/ViewPaneControls',
  'features/workspace/components/term',
  'features/workspace/components/view',
  'features/workspace/composables',
]

export async function mountWorkspace12(pinia: Pinia, generation: 'next' | 'classic', mode: 'grid' | 'stage' = 'grid'): Promise<Component> {
  localStorage.setItem('ccm.ws.layoutMode', mode)
  const [{ i18n }, { default: v118 }] = await Promise.all([import('../../i18n'), import('../../features/workspace/i18n/stage-v118')])
  i18n.global.mergeLocaleMessage('en', v118.en)
  i18n.global.mergeLocaleMessage('vi', v118.vi)
  const [{ useWorkspaceStore }, { useUiGenStore }, { default: WorkspaceView }] = await Promise.all([
    import('../../features/workspace/stores/workspace'),
    import('../../features/next/stores/uiGen'),
    import('../../features/workspace/components/WorkspaceView.vue'),
  ])
  const uiGen = useUiGenStore(pinia)
  if (uiGen.isNext !== (generation === 'next')) uiGen.setGeneration(generation)
  const workspace = useWorkspaceStore(pinia)
  const keys = Array.from({ length: 12 }, (_, i) => `pane-${i + 1}`)
  workspace.panes.splice(
    0,
    workspace.panes.length,
    ...keys.map((key, i) => ({ key, preset: PRESETS[i % 3]!, state: 'parked' as const, cwd: 'F:/work/orrery', project: 'F:/work/orrery' })),
  )
  const rows = [0, 1, 2].map((r) => even(keys.slice(r * 4, r * 4 + 4).map((pane) => ({ pane })), 'row'))
  workspace.tabs.splice(0, workspace.tabs.length, { key: 'tab-1', root: even(rows, 'col'), focus: 'pane-1', project: 'F:/work/orrery' })
  workspace.activate('pane-1')
  return defineComponent({ setup: () => () => h(WorkspaceView, { visible: true }) })
}

export const settle = (): Promise<void> => new Promise((r) => setTimeout(r, 1200))

export async function mountWorkspaceEmpty(pinia: Pinia): Promise<Component> {
  localStorage.setItem('ccm.ws.layoutMode', 'grid')
  const [{ useWorkspaceStore }, { default: WorkspaceView }] = await Promise.all([
    import('../../features/workspace/stores/workspace'),
    import('../../features/workspace/components/WorkspaceView.vue'),
  ])
  const workspace = useWorkspaceStore(pinia)
  workspace.panes.splice(0, workspace.panes.length)
  workspace.tabs.splice(0, workspace.tabs.length)
  workspace.recentDirs = ['F:/work/orrery', 'F:/work/launcher']
  return defineComponent({ setup: () => () => h(WorkspaceView, { visible: true }) })
}
