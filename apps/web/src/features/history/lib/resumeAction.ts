import { isAgentSessionId } from '@ccm/shared'

export type ResumeReason = 'noTerminals' | 'noId' | 'noFolder' | 'running'
export type ResumeAction = 'goToPane' | 'chooseFolder'

export interface ResumeInput {
  hasTerminals: boolean
  sessionId?: string
  cwd?: string
  runningElsewhere: boolean
  hasOpenPane: boolean
  paneKey?: string | null
}

export interface ResumeState {
  reason: ResumeReason | null
  action: ResumeAction | null
}

export function resumeState(input: ResumeInput): ResumeState {
  if (!input.hasTerminals) return { reason: 'noTerminals', action: null }
  if (!input.sessionId || !isAgentSessionId(input.sessionId)) return { reason: 'noId', action: null }
  if (!input.cwd) return { reason: 'noFolder', action: 'chooseFolder' }
  if (input.runningElsewhere && !input.hasOpenPane) return { reason: 'running', action: input.paneKey ? 'goToPane' : null }
  return { reason: null, action: null }
}

const fold = (s: string): string => s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase()

export function filterSessions<T extends { title: string; cwd?: string; gitBranch?: string; model?: string }>(rows: readonly T[], query: string): readonly T[] {
  const tokens = fold(query).split(/\s+/).filter(Boolean)
  if (!tokens.length) return rows
  return rows.filter((r) => {
    const hay = fold(`${r.title} ${r.cwd ?? ''} ${r.gitBranch ?? ''} ${r.model ?? ''}`)
    return tokens.every((tk) => hay.includes(tk))
  })
}
