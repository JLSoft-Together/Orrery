export type OverviewState = 'failed' | 'asked' | 'working' | 'done' | 'idle'

export const OVERVIEW_VISIBLE = 12
export const OVERVIEW_LINES = 3
export const OVERVIEW_LINE_MAX = 120

export type GridDir = 'left' | 'right' | 'up' | 'down'

const RANK: Record<OverviewState, number> = { failed: 0, asked: 0, working: 1, done: 2, idle: 3 }

export const stateRank = (state: OverviewState): number => RANK[state]

export function overviewState(rail: string): OverviewState {
  if (rail === 'failed') return 'failed'
  if (rail === 'asked') return 'asked'
  if (rail === 'working' || rail === 'subagents' || rail === 'starting') return 'working'
  if (rail === 'done') return 'done'
  return 'idle'
}

export function sortCards<T extends { state: OverviewState }>(cards: readonly T[]): T[] {
  return cards.map((card, i) => ({ card, i })).sort((a, b) => stateRank(a.card.state) - stateRank(b.card.state) || a.i - b.i).map((x) => x.card)
}

export function tailLines(text: string, n = OVERVIEW_LINES): string[] {
  const rows = text
    .split(/\r?\n/)
    .map((r) => r.replace(/\s+$/, ''))
    .filter((r) => r.trim())
  return rows.slice(-n).map((r) => (r.length > OVERVIEW_LINE_MAX ? r.slice(0, OVERVIEW_LINE_MAX) : r))
}

function fold(text: string): string {
  return text
    .toLowerCase()
    .normalize('NFD')
    .replace(/\p{M}/gu, '')
    .replace(/đ/g, 'd')
}

export function matchCards(cards: readonly { project: string; title: string; kind: string }[], query: string): boolean[] {
  const terms = fold(query).split(/\s+/).filter(Boolean)
  if (!terms.length) return cards.map(() => true)
  return cards.map((c) => {
    const hay = fold(`${c.project} ${c.title} ${c.kind}`)
    return terms.every((t) => hay.includes(t))
  })
}

export function stepMatch(matches: readonly boolean[], from: number, step: 1 | -1): number {
  const n = matches.length
  for (let i = 1; i <= n; i++) {
    const at = (((from + step * i) % n) + n) % n
    if (matches[at]) return at
  }
  return from
}

export function settle(matches: readonly boolean[], index: number): number {
  if (matches[index]) return index
  const first = matches.indexOf(true)
  return first < 0 ? index : first
}

export function moveGrid(matches: readonly boolean[], from: number, dir: GridDir, cols: number): number {
  if (dir === 'left') return stepMatch(matches, from, -1)
  if (dir === 'right') return stepMatch(matches, from, 1)
  const step = (dir === 'down' ? 1 : -1) * Math.max(1, cols)
  for (let at = from + step; at >= 0 && at < matches.length; at += step) if (matches[at]) return at
  return from
}

export function startIndex(keys: readonly string[], currentKey: string | null, previousKey: string | null, step: 1 | -1): number {
  const n = keys.length
  if (!n) return 0
  const prev = previousKey ? keys.indexOf(previousKey) : -1
  if (prev >= 0) return prev
  const cur = currentKey ? keys.indexOf(currentKey) : -1
  if (cur < 0) return step > 0 ? 0 : n - 1
  return (((cur + step) % n) + n) % n
}

export function typedChar(e: { key: string; altKey: boolean; metaKey: boolean }): string | null {
  if (e.altKey || e.metaKey || e.key.length !== 1) return null
  return e.key
}

export function nextQuery(query: string, e: { key: string; altKey: boolean; metaKey: boolean }): string | null {
  if (e.key === 'Backspace') return query.slice(0, -1)
  const ch = typedChar(e)
  if (ch === null) return null
  if (ch === ' ') return query && !query.endsWith(' ') ? `${query} ` : null
  return query + ch
}
