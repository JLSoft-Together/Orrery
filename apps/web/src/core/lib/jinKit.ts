export interface JinLibModule {
  id: string
  platform: string
  summary: string
  tags: string[]
}

export interface JinGlossaryRow {
  avoid: string
  use: string
  strict: boolean
}

interface JinKitBridge {
  jinLibIndex?: () => Promise<unknown>
  jinGlossary?: () => Promise<unknown>
}

const bridge = (window as unknown as { ccmDesktop?: JinKitBridge }).ccmDesktop

export const hasJinKit = typeof bridge?.jinLibIndex === 'function' && typeof bridge?.jinGlossary === 'function'

const TIMEOUT_MS = 4000

function withTimeout<T>(p: Promise<T> | undefined, fallback: T): Promise<T> {
  if (!p) return Promise.resolve(fallback)
  return new Promise<T>((resolve) => {
    const timer = setTimeout(() => resolve(fallback), TIMEOUT_MS)
    p.then(
      (v) => {
        clearTimeout(timer)
        resolve(v)
      },
      () => {
        clearTimeout(timer)
        resolve(fallback)
      },
    )
  })
}

const str = (v: unknown): string => (typeof v === 'string' ? v : '')

export function cleanModules(raw: unknown): JinLibModule[] {
  if (!Array.isArray(raw)) return []
  const out: JinLibModule[] = []
  for (const m of raw) {
    if (!m || typeof m !== 'object') continue
    const r = m as Record<string, unknown>
    const id = str(r.id)
    if (!id) continue
    const tags = Array.isArray(r.tags) ? r.tags.filter((t): t is string => typeof t === 'string') : []
    out.push({ id, platform: str(r.platform), summary: str(r.summary), tags })
  }
  return out
}

export function cleanRules(raw: unknown): JinGlossaryRow[] {
  if (!Array.isArray(raw)) return []
  const out: JinGlossaryRow[] = []
  for (const m of raw) {
    if (!m || typeof m !== 'object') continue
    const r = m as Record<string, unknown>
    const avoid = str(r.avoid)
    const use = str(r.use)
    if (avoid && use) out.push({ avoid, use, strict: r.strict === true })
  }
  return out
}

export const jinLibIndex = async (): Promise<JinLibModule[]> => cleanModules(await withTimeout(bridge?.jinLibIndex?.(), null))
export const jinGlossary = async (): Promise<JinGlossaryRow[]> => cleanRules(await withTimeout(bridge?.jinGlossary?.(), null))
