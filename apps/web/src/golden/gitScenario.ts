import type { CheckState, WtCleanup } from '../core/lib/preview'
import { isCheckLive, onCheckDone, runCheck, startCheckFromPhone, type CheckRunDeps } from '../features/git/lib/checklist'
import { cleanupWorktree, type PaneLike, type RemoveReply } from '../features/git/lib/worktreeFlow'

export interface CleanupScenario {
  check: WtCleanup
  run?: WtCleanup
  panes?: PaneLike[]
  removes: (RemoveReply | null)[]
}

export async function cleanupScenario(input: CleanupScenario): Promise<{ outcome: unknown; log: unknown[][] }> {
  const log: unknown[][] = []
  let n = 0
  const outcome = await cleanupWorktree('root', 'feat', {
    check: async (root, branch) => (log.push(['check', root, branch]), input.check),
    run: async (root, branch) => (log.push(['run', root, branch]), input.run ?? { ok: true, path: '' }),
    panes: () => input.panes ?? [],
    closePanes: (keys) => void log.push(['close', keys]),
    remove: async (root, path) => {
      log.push(['remove', root, path])
      const list = input.removes
      return list[Math.min(n++, list.length - 1)] ?? null
    },
    wait: async (ms) => void log.push(['wait', ms]),
  })
  return { outcome, log }
}

export interface CheckScenario {
  dir: string
  script: string
  head: string
  result: { code: number } | null
  launchThrows?: boolean
  subscribers?: number
  unsubscribe?: boolean
}

export async function checkScenario(input: CheckScenario): Promise<{ state: CheckState; reports: [CheckState, string][]; launched: string[]; notified: number; live: boolean }> {
  const reports: [CheckState, string][] = []
  const launched: string[] = []
  const deps: CheckRunDeps = {
    head: async () => input.head,
    report: async (s, h) => void reports.push([s, h]),
    launch: (script) => {
      if (input.launchThrows) throw new Error('no pane')
      launched.push(script)
      return 'pane-1'
    },
    wait: async () => input.result,
  }
  let notified = 0
  const offs = Array.from({ length: input.subscribers ?? 0 }, () => onCheckDone(input.dir, () => void notified++))
  if (input.unsubscribe) for (const off of offs) off()
  const state = await runCheck(input.dir, input.script, deps)
  const live = isCheckLive(input.dir)
  for (const off of offs) off()
  return { state, reports, launched, notified, live }
}

export interface PhoneScenario {
  dir: string
  integration: boolean
  script: string | null
}

export async function phoneScenario(input: PhoneScenario): Promise<{ result: unknown; launched: string[] }> {
  const launched: string[] = []
  const result = await startCheckFromPhone(input.dir, {
    integration: () => input.integration,
    script: async () => input.script,
    head: async () => 'abc1234',
    report: async () => undefined,
    launch: (s) => (launched.push(s), 'pane-1'),
    wait: async () => ({ code: 0 }),
  })
  for (let i = 0; i < 20 && isCheckLive(input.dir); i++) await Promise.resolve()
  return { result, launched }
}
