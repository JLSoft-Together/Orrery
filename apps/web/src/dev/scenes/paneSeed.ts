import type { Pinia } from 'pinia'
import type { TerminalSession } from '@ccm/shared'
import { NOW } from './helpers'

export interface SeedOptions {
  status: 'idle' | 'working'
  limitHit?: boolean
  limits: Record<string, { usedPct: number; resetsAt: number }>
}

export async function seedClaudePane(pinia: Pinia, opts: SeedOptions): Promise<void> {
  const [{ useAccountsStore }, { useWorkspaceStore }, { useTerminalsStore }] = await Promise.all([
    import('@features/accounts'),
    import('../../features/workspace/stores/workspace'),
    import('../../core/stores/terminals'),
  ])
  useAccountsStore(pinia).setLimits('claude', opts.limits)
  const workspace = useWorkspaceStore(pinia)
  workspace.panes.splice(0, workspace.panes.length, {
    key: 'pane-1',
    preset: 'claude',
    state: 'running',
    cwd: 'F:\\work\\demo',
    terminalId: 'term-1',
    agentSessionId: 'sess-1',
    account: 'system',
  })
  const term = {
    id: 'term-1',
    title: 'demo',
    status: opts.status,
    cwd: 'F:\\work\\demo',
    provider: 'claude',
    startedAt: new Date(NOW - 600_000).toISOString(),
    ...(opts.limitHit ? { limitHit: { at: new Date(NOW - 60_000).toISOString(), resetsAt: new Date(NOW + 2 * 3_600_000).toISOString(), window: 'five_hour' } } : {}),
  } as TerminalSession
  useTerminalsStore(pinia).upsert(term)
}

export const LIMITS_OK = {
  system: { usedPct: 62, resetsAt: NOW + 3 * 3_600_000 },
  'acc-work': { usedPct: 18, resetsAt: NOW + 90 * 60_000 },
}

export const LIMITS_EXHAUSTED = {
  system: { usedPct: 100, resetsAt: NOW + 2 * 3_600_000 },
  'acc-work': { usedPct: 100, resetsAt: NOW + 150 * 60_000 },
}

export const LIMIT_HIT = { at: new Date(NOW - 60_000).toISOString(), resetsAt: new Date(NOW + 2 * 3_600_000).toISOString(), window: 'five_hour' }
