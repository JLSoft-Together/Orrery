export type ErrorSeenKind = 'run' | 'tool' | 'pane'

export interface ErrorSeenInput {
  project: string
  kind: ErrorSeenKind
  text: string
  id: string
}

export interface ErrorSeenHit {
  count: number
  prev: number | null
}

export const ERROR_SEEN_SHOW_MIN = 2
const CACHE_MAX = 100
const TEXT_MAX = 8000

interface SeenBridge {
  errorSeen?: (input: unknown) => Promise<unknown>
}

const bridge = (): SeenBridge | undefined => (window as unknown as { ccmDesktop?: SeenBridge }).ccmDesktop
const cache = new Map<string, Promise<ErrorSeenHit | null>>()

export const runSeenText = (code: string, detail?: string | null): string => `${code}\n${detail ?? ''}`
export const toolSeenText = (tool: string | null, error: string | null): string => `${tool ?? ''}\n${error ?? ''}`

export function localDay(at: Date): string {
  const p = (n: number) => String(n).padStart(2, '0')
  return `${at.getFullYear()}-${p(at.getMonth() + 1)}-${p(at.getDate())}`
}

export function dayMonth(ms: number): string {
  const d = new Date(ms)
  return `${String(d.getDate()).padStart(2, '0')}/${String(d.getMonth() + 1).padStart(2, '0')}`
}

export function parseHit(raw: unknown): ErrorSeenHit | null {
  if (!raw || typeof raw !== 'object') return null
  const r = raw as Record<string, unknown>
  if (typeof r.count !== 'number' || !Number.isInteger(r.count) || r.count < 1) return null
  const prev = typeof r.prev === 'number' && Number.isFinite(r.prev) && r.prev > 0 ? r.prev : null
  return { count: r.count, prev }
}

export const shownHit = (hit: ErrorSeenHit | null): hit is ErrorSeenHit & { prev: number } => !!hit && hit.count >= ERROR_SEEN_SHOW_MIN && hit.prev !== null

export const hasErrorSeen = (): boolean => typeof bridge()?.errorSeen === 'function'

export function noteErrorSeen(input: ErrorSeenInput, now: Date = new Date()): Promise<ErrorSeenHit | null> {
  const call = bridge()?.errorSeen
  if (!call || !input.project || !input.id || !input.text.trim()) return Promise.resolve(null)
  const key = `${input.kind}\u0000${input.id}`
  const hit = cache.get(key)
  if (hit) return hit
  const text = input.text.length > TEXT_MAX ? input.text.slice(-TEXT_MAX) : input.text
  const next = call({ ...input, text, day: localDay(now) }).then(parseHit, () => null)
  cache.set(key, next)
  while (cache.size > CACHE_MAX) cache.delete(cache.keys().next().value as string)
  return next
}

export function textId(text: string): string {
  let h = 5381
  for (let i = 0; i < text.length; i++) h = ((h << 5) + h + text.charCodeAt(i)) >>> 0
  return h.toString(36)
}
