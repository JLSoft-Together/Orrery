export const TRANSCRIPT_SEARCH_PREFIX = '>t '
export const TRANSCRIPT_SEARCH_MAX_SESSIONS = 40
export const TRANSCRIPT_SEARCH_MAX_HITS = 80
export const TRANSCRIPT_SEARCH_PER_SESSION = 3
export const TRANSCRIPT_SEARCH_QUERY_MAX = 200

export type TranscriptHitKind = 'text' | 'tool' | 'file'
export type TranscriptAgent = 'claude' | 'codex'

export interface TranscriptHit {
  turn: number | null
  kind: TranscriptHitKind
  lines: string[]
}

export interface TranscriptSession {
  agent: TranscriptAgent
  sessionId: string
  cwd: string
  title?: string
  lastAt: string
  hits: TranscriptHit[]
}

export type TranscriptSearchState = 'done' | 'capped' | 'timeout' | 'cancelled' | 'failed'

export interface TranscriptSearchProgress {
  searchId: string
  filesDone: number
  filesTotal: number
  sessions: TranscriptSession[]
}

export interface TranscriptSearchDone {
  searchId: string
  state: TranscriptSearchState
  filesDone: number
  filesTotal: number
  sessions: number
  hits: number
}
