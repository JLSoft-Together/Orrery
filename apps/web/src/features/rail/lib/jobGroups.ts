import { jobKey } from '../../workspace/lib/jobLabel'

import type { RailState } from './railModel'

export const NO_JOB = ''

export const stateDone = (s: RailState): boolean => s === 'done' || s === 'idle'

export interface JobGroup<T> {
  key: string
  label: string
  items: T[]
  done: number
  total: number
}

export function groupByJob<T extends { job?: string }>(items: readonly T[], isDone: (item: T) => boolean = () => false): JobGroup<T>[] {
  const map = new Map<string, JobGroup<T>>()
  for (const item of items) {
    const key = item.job ? jobKey(item.job) : NO_JOB
    let g = map.get(key)
    if (!g) {
      g = { key, label: item.job ?? '', items: [], done: 0, total: 0 }
      map.set(key, g)
    }
    g.items.push(item)
    g.total++
    if (isDone(item)) g.done++
  }
  const named = [...map.values()].filter((g) => g.key !== NO_JOB)
  const none = map.get(NO_JOB)
  return none ? [...named, none] : named
}

export function allDone<T extends { job?: string }>(items: readonly T[], isDone: (item: T) => boolean, minPanes = 2): Map<string, { label: string; done: boolean; total: number }> {
  const out = new Map<string, { label: string; done: boolean; total: number }>()
  for (const g of groupByJob(items, isDone)) {
    if (g.key === NO_JOB || g.total < minPanes) continue
    out.set(g.key, { label: g.label, done: g.done === g.total, total: g.total })
  }
  return out
}

export function newlyDone(prev: ReadonlyMap<string, boolean> | null, next: ReadonlyMap<string, { label: string; done: boolean; total: number }>): { label: string; total: number }[] {
  if (!prev) return []
  const out: { label: string; total: number }[] = []
  for (const [key, v] of next) if (v.done && prev.get(key) === false) out.push({ label: v.label, total: v.total })
  return out
}

export const doneMap = (m: ReadonlyMap<string, { done: boolean }>): Map<string, boolean> => new Map([...m].map(([k, v]) => [k, v.done] as const))
