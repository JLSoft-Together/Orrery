import type { RailCluster, RailRow, RailState } from '../../rail/lib/railModel'

const NEED_RANK: Partial<Record<RailState, number>> = { asked: 0, failed: 1 }

export const isNeed = (state: RailState): boolean => state in NEED_RANK

export interface StageProject {
  key: string
  name: string
  dir: string | null
  rows: RailRow[]
  chips: string[]
  active: boolean
}

export interface StageList {
  needs: Array<{ row: RailRow; project: string }>
  projects: StageProject[]
}

export function stageList(clusters: readonly RailCluster[], paneKeysOf: (tabKey: string) => readonly string[]): StageList {
  const needs: StageList['needs'] = []
  const projects: StageProject[] = []
  for (const c of clusters) {
    if (!c.live) continue
    const all = c.checkouts.flatMap((k) => k.rows)
    const agents = all.filter((r) => r.kind === 'agent' || (r.kind === 'other' && r.pane.kind === 'run'))
    const rowKeys = new Set(agents.map((r) => r.paneKey))
    for (const r of agents) if (isNeed(r.state)) needs.push({ row: r, project: c.name })
    const chips = [...new Set(c.tabKeys.flatMap(paneKeysOf))].filter((k) => !rowKeys.has(k))
    projects.push({
      key: c.key,
      name: c.name,
      dir: c.root ?? c.checkouts.find((k) => k.path)?.path ?? null,
      rows: agents.filter((r) => !isNeed(r.state)),
      chips,
      active: c.active,
    })
  }
  needs.sort((a, b) => NEED_RANK[a.row.state]! - NEED_RANK[b.row.state]! || a.row.since - b.row.since || a.row.paneKey.localeCompare(b.row.paneKey))
  return { needs, projects }
}

export const STAGE_WORD: Record<RailState, string> = {
  failed: 'failed',
  asked: 'asked',
  ended: 'ended',
  working: 'working',
  subagents: 'working',
  done: 'done',
  starting: 'starting',
  idle: 'idle',
  parked: 'parked',
}

export const STAGE_BADGE: Record<RailState, string> = {
  failed: 'error',
  asked: 'waiting',
  ended: 'completed',
  working: 'working',
  subagents: 'working',
  done: 'completed',
  starting: 'idle',
  idle: 'idle',
  parked: 'stale',
}
