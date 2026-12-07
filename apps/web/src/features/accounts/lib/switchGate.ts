import type { TerminalStatus } from '@ccm/shared'
import type { AccountInfo } from './bridge'

export type BlockReason = 'provider' | 'state' | 'login' | 'same' | 'session' | 'busy' | 'elsewhere'

export interface SwitchInput {
  provider: 'claude' | 'codex' | null
  paneState: string
  sessionId: string | undefined
  status: TerminalStatus | undefined
  limitHit: boolean
  elsewhere: boolean
  currentId: string
  target: AccountInfo | null
}

export function switchBlock(i: SwitchInput): BlockReason | null {
  if (!i.provider) return 'provider'
  if (!i.target || !i.target.loggedIn) return 'login'
  if (i.target.id === i.currentId) return 'same'
  if (i.paneState !== 'running') return 'state'
  if (!i.sessionId) return 'session'
  if (!i.limitHit) {
    if (i.status === 'working') return 'busy'
    if (i.status !== 'idle' && i.status !== 'waiting') return 'session'
  }
  if (i.elsewhere) return 'elsewhere'
  return null
}

export interface SessionOwner {
  id: string
  status: string
  processId?: number
  claudeSessionId?: string
  codexSessionId?: string
}

export function openElsewhere(sessionId: string, ownTerminalId: string | undefined, terminals: readonly SessionOwner[]): boolean {
  return terminals.some(
    (t) => t.id !== ownTerminalId && t.status !== 'stale' && t.processId !== undefined && (t.claudeSessionId === sessionId || t.codexSessionId === sessionId),
  )
}
