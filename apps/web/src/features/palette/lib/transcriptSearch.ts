import { isAgentSessionId, TRANSCRIPT_SEARCH_PER_SESSION, TRANSCRIPT_SEARCH_QUERY_MAX, type TranscriptHit, type TranscriptHitKind, type TranscriptSession } from '@ccm/shared'

const PREFIX_RE = /^\s*>t\s+/
const KINDS: readonly TranscriptHitKind[] = ['text', 'tool', 'file']
const LINE_MAX = 200

export const TRANSCRIPT_DEBOUNCE_MS = 220
export const TRANSCRIPT_MIN_CHARS = 2

export function parseTranscriptQuery(query: string): string | null {
  const m = PREFIX_RE.exec(query)
  return m ? query.slice(m[0].length).trim().slice(0, TRANSCRIPT_SEARCH_QUERY_MAX) : null
}

type Obj = Record<string, unknown>
const isObj = (v: unknown): v is Obj => !!v && typeof v === 'object' && !Array.isArray(v)
const str = (v: unknown, max: number): string | null => (typeof v === 'string' && v.length > 0 ? v.slice(0, max) : null)

function parseHit(raw: unknown): TranscriptHit | null {
  if (!isObj(raw)) return null
  const kind = KINDS.find((k) => k === raw.kind)
  const turn = typeof raw.turn === 'number' && Number.isSafeInteger(raw.turn) && raw.turn >= 0 ? raw.turn : null
  const lines = Array.isArray(raw.lines) ? raw.lines.flatMap((l) => str(l, LINE_MAX) ?? []).slice(0, 2) : []
  return kind && lines.length ? { turn, kind, lines } : null
}

export function parseSessions(raw: unknown): TranscriptSession[] {
  if (!Array.isArray(raw)) return []
  return raw.flatMap((s) => {
    if (!isObj(s)) return []
    const agent = s.agent === 'claude' || s.agent === 'codex' ? s.agent : null
    const sessionId = str(s.sessionId, 100)
    const cwd = str(s.cwd, 1024)
    const hits = Array.isArray(s.hits) ? s.hits.flatMap((h) => parseHit(h) ?? []).slice(0, TRANSCRIPT_SEARCH_PER_SESSION) : []
    if (!agent || !sessionId || !cwd || !hits.length) return []
    const title = str(s.title, 120)
    return [{ agent, sessionId, cwd, lastAt: str(s.lastAt, 40) ?? '', hits, ...(title ? { title } : {}) }]
  })
}

export function projectName(cwd: string): string {
  const parts = cwd.split(/[\\/]+/).filter(Boolean)
  return parts[parts.length - 1] ?? cwd
}

export interface TranscriptRow {
  index: number
  session: TranscriptSession
  hit: TranscriptHit
}

export interface TranscriptSessionGroup {
  session: TranscriptSession
  rows: TranscriptRow[]
}

export interface TranscriptProjectGroup {
  key: string
  name: string
  cwd: string
  sessions: TranscriptSessionGroup[]
}

const dirKey = (cwd: string): string => cwd.replace(/[\\/]+$/, '').toLowerCase()

export function groupTranscript(sessions: readonly TranscriptSession[]): { groups: TranscriptProjectGroup[]; rows: TranscriptRow[] } {
  const byKey = new Map<string, TranscriptProjectGroup>()
  for (const s of sessions) {
    const key = dirKey(s.cwd)
    let g = byKey.get(key)
    if (!g) byKey.set(key, (g = { key, name: projectName(s.cwd), cwd: s.cwd, sessions: [] }))
    g.sessions.push({ session: s, rows: [] })
  }
  const groups = [...byKey.values()]
  const rows: TranscriptRow[] = []
  for (const g of groups) {
    for (const sg of g.sessions) {
      for (const hit of sg.session.hits) {
        const row = { index: rows.length, session: sg.session, hit }
        sg.rows.push(row)
        rows.push(row)
      }
    }
  }
  return { groups, rows }
}

export interface TranscriptChatRequest {
  session: TranscriptSession
  turn: number | null
}

export function resumeCommand(s: Pick<TranscriptSession, 'agent' | 'sessionId'>): string | null {
  if (!isAgentSessionId(s.sessionId)) return null
  return s.agent === 'codex' ? `codex resume ${s.sessionId}` : `claude --resume ${s.sessionId}`
}
