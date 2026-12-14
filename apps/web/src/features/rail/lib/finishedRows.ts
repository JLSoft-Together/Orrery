import type { RailState } from './railModel'

export interface FinishedCandidate {
  state: RailState
  branch?: string | null
  dir?: string | null
  focused?: boolean
}

export interface ProbeCandidate extends FinishedCandidate {
  worktree?: boolean
}

export type MergedLookup = (dir: string, branch: string) => boolean | undefined

const RESTING: ReadonlySet<RailState> = new Set<RailState>(['idle', 'done'])

export const isResting = (state: RailState): boolean => RESTING.has(state)

export function isFinishedRow(row: FinishedCandidate, merged: MergedLookup): boolean {
  if (row.focused || !isResting(row.state) || !row.dir || !row.branch) return false
  return merged(row.dir, row.branch) === true
}

export function splitFinished<T extends FinishedCandidate>(rows: readonly T[], merged: MergedLookup, enabled: boolean, keep?: (row: T) => boolean): { live: T[]; finished: T[] } {
  if (!enabled) return { live: [...rows], finished: [] }
  const live: T[] = []
  const finished: T[] = []
  for (const r of rows) (!keep?.(r) && isFinishedRow(r, merged) ? finished : live).push(r)
  return { live, finished }
}

export function probeTargets(rows: readonly ProbeCandidate[]): Array<{ dir: string; branch: string }> {
  const seen = new Set<string>()
  const out: Array<{ dir: string; branch: string }> = []
  for (const r of rows) {
    if (!r.worktree || !r.dir || !r.branch) continue
    const key = `${r.dir}|${r.branch}`
    if (seen.has(key)) continue
    seen.add(key)
    out.push({ dir: r.dir, branch: r.branch })
  }
  return out
}
