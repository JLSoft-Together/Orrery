import { defineComponent, h, type Component } from 'vue'
import type { Pinia } from 'pinia'
import { NOW } from './helpers'

type Node = { pane: string } | { dir: 'row' | 'col'; ratio: number; a: Node; b: Node }

const even = (nodes: Node[]): Node => (nodes.length === 1 ? nodes[0]! : { dir: 'row', ratio: 1 / nodes.length, a: nodes[0]!, b: even(nodes.slice(1)) })

export interface StagePaneSpec {
  key: string
  project: string
  preset?: 'claude' | 'codex' | 'shell'
  browser?: string
  status?: 'working' | 'waiting' | 'idle'
  done?: boolean
  diff?: [number, number]
  question?: string
}

export interface StageSceneOpts {
  panes: StagePaneSpec[]
  active?: string
  mode?: 'stage' | 'grid'
  count?: 1 | 2
  pair?: { left: string; right: string }
  parked?: boolean
}

const MENU = [' Do you want to proceed?', ' ❯ 1. Yes', '   2. Yes, and don\'t ask again', '   3. No (esc)']

export const STAGE_COVERS = ['features/workspace/components/stage', 'features/workspace/lib/stage', 'features/workspace/stores/stage', 'features/workspace/composables/stage']

export const STAGE_DESKTOP = { ptyEndpoint: () => new Promise(() => undefined) }

export async function mountStage(pinia: Pinia, o: StageSceneOpts): Promise<Component> {
  localStorage.setItem('ccm.ws.layoutMode', o.mode ?? 'stage')
  localStorage.setItem('ccm.ws.stageCount', String(o.count ?? 1))
  if (o.pair) sessionStorage.setItem('ccm.ws.stagePair', JSON.stringify(o.pair))
  const [{ useWorkspaceStore }, { useTerminalsStore }, { useMenuQueueStore, parseTermMenu }, { i18n }, { default: v118 }, { default: WorkspaceView }] = await Promise.all([
    import('../../features/workspace/stores/workspace'),
    import('../../core/stores/terminals'),
    import('@features/click-menu'),
    import('../../i18n'),
    import('../../features/workspace/i18n/stage-v118'),
    import('../../features/workspace/components/WorkspaceView.vue'),
  ])
  i18n.global.mergeLocaleMessage('en', v118.en)
  i18n.global.mergeLocaleMessage('vi', v118.vi)
  const workspace = useWorkspaceStore(pinia)
  const terms = useTerminalsStore(pinia)
  const queue = useMenuQueueStore(pinia)
  workspace.recentDirs = ['F:/work/poker-trainer', 'F:/work/ios-launcher', 'F:/work/android-ads']
  workspace.preset = 'claude'
  workspace.panes.splice(
    0,
    workspace.panes.length,
    ...(o.panes.map((p) =>
      p.browser
        ? { key: p.key, kind: 'browser' as const, preset: 'shell' as const, url: p.browser, cwd: p.project, project: p.project }
        : {
            key: p.key,
            preset: p.preset ?? 'claude',
            state: o.parked ? ('parked' as const) : ('running' as const),
            cwd: p.project,
            project: p.project,
            ...(p.status ? { terminalId: `term-${p.key}`, sessionId: `s-${p.key}` } : {}),
            ...(p.done ? { attention: 'done' as const } : {}),
            ...(p.status === 'waiting' ? { attention: 'waiting' as const } : {}),
          },
    ) as never[]),
  )
  for (const p of o.panes) {
    if (!p.status) continue
    terms.upsert({
      id: `term-${p.key}`,
      title: '',
      status: p.status,
      cwd: p.project,
      provider: p.preset === 'codex' ? 'codex' : 'claude',
      startedAt: new Date(NOW - 900_000).toISOString(),
      statusSince: new Date(NOW - 60_000).toISOString(),
      ...(p.question ? { waitingFor: p.question } : {}),
      ...(p.diff ? { diff: { files: 2, insertions: p.diff[0], deletions: p.diff[1], untracked: 0 } } : {}),
    } as never)
    const menu = p.question ? parseTermMenu(MENU, { x: 0, y: 1 }) : null
    if (menu && p.question) queue.report(p.key, { menu, question: p.question }, NOW - 30_000)
  }
  const projects = [...new Set(o.panes.map((p) => p.project))]
  workspace.tabs.splice(
    0,
    workspace.tabs.length,
    ...projects.map((dir, i) => {
      const keys = o.panes.filter((p) => p.project === dir).map((p) => p.key)
      return { key: `tab-${i + 1}`, root: even(keys.map((pane) => ({ pane }))), focus: keys[0]!, project: dir }
    }),
  )
  const active = o.active ?? o.panes[0]?.key
  if (active) workspace.activate(active)
  return defineComponent({ setup: () => () => h(WorkspaceView, { visible: true }) })
}

export const stageSettle = (): Promise<void> => new Promise((r) => setTimeout(r, 1200))

export const MULTI: StagePaneSpec[] = [
  { key: 'ios-1', project: 'F:/work/ios-launcher', status: 'waiting', question: 'Cho chạy npm test?' },
  { key: 'ios-2', project: 'F:/work/ios-launcher', status: 'idle' },
  { key: 'poker-1', project: 'F:/work/poker-trainer', status: 'working', diff: [86, 12] },
  { key: 'poker-2', project: 'F:/work/poker-trainer', preset: 'codex', status: 'idle', done: true, diff: [4, 1] },
  { key: 'poker-sh', project: 'F:/work/poker-trainer', preset: 'shell' },
  { key: 'poker-web', project: 'F:/work/poker-trainer', browser: 'http://localhost:5173/' },
  { key: 'ads-1', project: 'F:/work/android-ads', preset: 'codex', status: 'waiting', question: 'Nhánh nào?' },
]

export const PAIR: StagePaneSpec[] = [
  { key: 'poker-1', project: 'F:/work/poker-trainer', status: 'working', diff: [12, 3] },
  { key: 'poker-2', project: 'F:/work/poker-trainer', preset: 'codex', status: 'idle', done: true, diff: [4, 1] },
]
