import { dirKey } from '../../../core/stores/favorites'

export const SETS_KEY = 'ccm.projectSets.v1'
export const DAYS_KEY = 'ccm.projectDays.v1'
export const DISMISS_KEY = 'ccm.projectSetsDismissed.v1'

export const SUGGEST_MIN_DAYS = 3
export const KEEP_DAYS = 30
export const MAX_SETS = 8
export const MAX_ITEMS = 6

export interface ProjectSetItem {
  root: string
  layoutId?: string
}

export interface ProjectSet {
  id: string
  name: string
  items: ProjectSetItem[]
  createdAt: string
}

export type ProjectDays = Record<string, Record<string, string>>

export interface PairSuggestion {
  a: string
  b: string
  days: number
}

export const dayOf = (d: Date): string => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`

export function recordDay(days: ProjectDays, day: string, roots: readonly string[]): { days: ProjectDays; changed: boolean } {
  const today = { ...(days[day] ?? {}) }
  let changed = false
  for (const root of roots) {
    const key = dirKey(root)
    if (key && !today[key]) {
      today[key] = root
      changed = true
    }
  }
  if (!changed) return { days, changed }
  const next: ProjectDays = { ...days, [day]: today }
  const keep = Object.keys(next).sort().slice(-KEEP_DAYS)
  for (const k of Object.keys(next)) if (!keep.includes(k)) delete next[k]
  return { days: next, changed }
}

export const pairKey = (a: string, b: string): string => [dirKey(a), dirKey(b)].sort().join('|')

export function suggestPairs(days: ProjectDays, sets: readonly ProjectSet[], dismissed: readonly string[], minDays = SUGGEST_MIN_DAYS): PairSuggestion[] {
  const counts = new Map<string, { a: string; b: string; days: number }>()
  for (const day of Object.values(days)) {
    const roots = Object.values(day)
    for (let i = 0; i < roots.length; i++)
      for (let j = i + 1; j < roots.length; j++) {
        const k = pairKey(roots[i]!, roots[j]!)
        const hit = counts.get(k)
        if (hit) hit.days++
        else counts.set(k, { a: roots[i]!, b: roots[j]!, days: 1 })
      }
  }
  const covered = (a: string, b: string): boolean => {
    const ka = dirKey(a)
    const kb = dirKey(b)
    return sets.some((s) => {
      const keys = s.items.map((i) => dirKey(i.root))
      return keys.includes(ka) && keys.includes(kb)
    })
  }
  return [...counts.entries()]
    .filter(([k, v]) => v.days >= minDays && !dismissed.includes(k) && !covered(v.a, v.b))
    .map(([, v]) => v)
    .sort((x, y) => y.days - x.days || pairKey(x.a, x.b).localeCompare(pairKey(y.a, y.b)))
}

export const folderName = (path: string): string => path.split(/[\\/]/).filter(Boolean).pop() ?? path

export const suggestedName = (roots: readonly string[]): string => roots.map(folderName).join(' + ')

export function addSet(sets: readonly ProjectSet[], input: { name: string; items: ProjectSetItem[] }, now: Date, id: string): ProjectSet[] | null {
  const seen = new Set<string>()
  const items = input.items.filter((i) => {
    const k = dirKey(i.root)
    if (!k || seen.has(k)) return false
    seen.add(k)
    return true
  })
  if (items.length < 2 || items.length > MAX_ITEMS || sets.length >= MAX_SETS) return null
  const name = input.name.trim().slice(0, 60) || suggestedName(items.map((i) => i.root))
  return [...sets, { id, name, items, createdAt: now.toISOString() }]
}

export const removeSet = (sets: readonly ProjectSet[], id: string): ProjectSet[] => sets.filter((s) => s.id !== id)

export function setLayout(sets: readonly ProjectSet[], id: string, root: string, layoutId: string | undefined): ProjectSet[] {
  const key = dirKey(root)
  return sets.map((s) => (s.id === id ? { ...s, items: s.items.map((i) => (dirKey(i.root) === key ? { root: i.root, ...(layoutId ? { layoutId } : {}) } : i)) } : s))
}

export function cleanSets(raw: unknown): ProjectSet[] {
  if (!Array.isArray(raw)) return []
  const out: ProjectSet[] = []
  for (const s of raw) {
    if (!s || typeof s !== 'object') continue
    const r = s as Record<string, unknown>
    if (typeof r.id !== 'string' || typeof r.name !== 'string' || !Array.isArray(r.items)) continue
    const items = r.items
      .filter((i): i is Record<string, unknown> => !!i && typeof i === 'object' && typeof (i as Record<string, unknown>).root === 'string' && !!(i as Record<string, unknown>).root)
      .slice(0, MAX_ITEMS)
      .map((i) => ({ root: i.root as string, ...(typeof i.layoutId === 'string' && i.layoutId ? { layoutId: i.layoutId } : {}) }))
    if (items.length >= 2) out.push({ id: r.id, name: r.name.slice(0, 60), items, createdAt: typeof r.createdAt === 'string' ? r.createdAt : '' })
  }
  return out.slice(0, MAX_SETS)
}

export interface GitSummary {
  branch: string | null
  changed: number
  ahead: number
  behind: number
}

export type GitChipState = 'clean' | 'dirty' | 'behind'

export function gitState(g: GitSummary): GitChipState {
  if (g.changed > 0) return 'dirty'
  if (g.behind > 0) return 'behind'
  return 'clean'
}

export type ItemPlan = { kind: 'layout'; layoutId: string } | { kind: 'launch' }

export function planItem(item: ProjectSetItem, layouts: ReadonlyArray<{ id: string; openOnStart?: boolean }>): ItemPlan {
  const picked = item.layoutId ? layouts.find((l) => l.id === item.layoutId) : undefined
  const chosen = picked ?? layouts.find((l) => l.openOnStart)
  return chosen ? { kind: 'layout', layoutId: chosen.id } : { kind: 'launch' }
}
