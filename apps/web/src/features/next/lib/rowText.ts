import type { RailState } from '../../rail/lib/railModel'
import type { LiveRow } from './railLive'

export type RowStatus = 'working' | 'waiting' | 'idle' | 'error'
export type ElapsedUnit = 's' | 'm' | 'h' | 'd'

export function rowStatusOf(state: RailState): RowStatus {
  switch (state) {
    case 'failed':
      return 'error'
    case 'asked':
      return 'waiting'
    case 'working':
    case 'subagents':
    case 'starting':
      return 'working'
    default:
      return 'idle'
  }
}

export function elapsedParts(ms: number): { unit: ElapsedUnit; n: number } | null {
  const s = Math.floor(Math.max(0, ms) / 1000)
  if (s < 1) return null
  if (s < 60) return { unit: 's', n: s }
  const m = Math.floor(s / 60)
  if (m < 60) return { unit: 'm', n: m }
  const h = Math.floor(m / 60)
  if (h < 24) return { unit: 'h', n: h }
  return { unit: 'd', n: Math.floor(h / 24) }
}

export const CHIP_CLIP = 40

export function toolLine(name: string | null | undefined, summary: string | null | undefined): string | null {
  const head = name?.trim() ?? ''
  const tail = summary?.replace(/\s+/g, ' ').trim() ?? ''
  if (!head) return tail || null
  if (!tail || tail === head) return head
  return `${head} ${tail}`
}

export function clipText(text: string, max = CHIP_CLIP): string {
  const chars = [...text]
  return chars.length <= max ? text : `${chars.slice(0, max - 1).join('').trimEnd()}…`
}

export function chipHead(r: Pick<LiveRow, 'state' | 'tool'>, word: string): string {
  return r.state === 'working' && r.tool ? clipText(r.tool) : word
}

export function rowToolLine(r: Pick<LiveRow, 'state' | 'tool' | 'waitText' | 'stateText'>): string | null {
  if (r.state === 'working') return r.tool
  if (r.state === 'asked') return r.waitText ?? r.stateText
  if (r.state === 'failed') return r.stateText
  return null
}
