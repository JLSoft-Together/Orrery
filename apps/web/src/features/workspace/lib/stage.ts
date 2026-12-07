import type { Box } from './splitLayout'

export type WsMode = 'stage' | 'grid'
export type StageCount = 1 | 2
export type StageSeg = '1' | '2' | 'grid'

export interface StagePair {
  left: string | null
  right: string | null
}

export const MODE_KEY = 'ccm.ws.layoutMode'
export const COUNT_KEY = 'ccm.ws.stageCount'
export const PAIR_KEY = 'ccm.ws.stagePair'

export const parseMode = (raw: string | null): WsMode => (raw === 'grid' ? 'grid' : 'stage')
export const parseCount = (raw: string | null): StageCount => (raw === '2' ? 2 : 1)

export function parsePair(raw: string | null): StagePair {
  try {
    const v = JSON.parse(raw ?? 'null') as Partial<StagePair> | null
    const str = (x: unknown): string | null => (typeof x === 'string' && x ? x : null)
    return { left: str(v?.left), right: str(v?.right) }
  } catch {
    return { left: null, right: null }
  }
}

export function followActive(pair: StagePair, active: string | null): StagePair {
  if (!active || active === pair.left || active === pair.right) return pair
  return { left: active, right: pair.right }
}

export function openBeside(pair: StagePair, key: string, active: string | null): StagePair {
  const left = active && active !== key ? active : pair.left && pair.left !== key ? pair.left : pair.right !== key ? pair.right : null
  return { left, right: key }
}

export interface StageInput {
  pair: StagePair
  count: StageCount
  active: string | null
  keys: readonly string[]
  single: boolean
  recent?: (key: string) => number
}

export function stageKeys(o: StageInput): string[] {
  const live = new Set(o.keys)
  const ok = (k: string | null): k is string => !!k && live.has(k)
  const first = ok(o.active) ? o.active : ok(o.pair.left) ? o.pair.left : (o.keys[0] ?? null)
  if (!first) return []
  const right = o.pair.right
  if (o.count !== 2 || o.single || !ok(right)) return [first]
  const left = first !== right ? first : ok(o.pair.left) && o.pair.left !== right ? o.pair.left : sidePick(o.keys, right, o.recent ?? (() => 0))
  return left ? [left, right] : [first]
}

export function stageBoxes(keys: readonly string[]): Map<string, Box> {
  if (keys.length === 2) return new Map([[keys[0]!, { x: 0, y: 0, w: 0.5, h: 1 }], [keys[1]!, { x: 0.5, y: 0, w: 0.5, h: 1 }]])
  return new Map(keys.slice(0, 1).map((k) => [k, { x: 0, y: 0, w: 1, h: 1 }]))
}

export function segOf(mode: WsMode, shown: number): StageSeg {
  return mode === 'grid' ? 'grid' : shown === 2 ? '2' : '1'
}

export function sidePick(keys: readonly string[], left: string | null, recent: (key: string) => number): string | null {
  return [...keys].filter((k) => k !== left).sort((a, b) => recent(b) - recent(a))[0] ?? null
}
