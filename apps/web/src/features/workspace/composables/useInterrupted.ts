import { ref } from 'vue'
import { shareOn } from '../../../core/lib/shareMode'
import { goneDirs } from '../lib/workspaceRestore'
import { snapshotOf } from '../lib/paneSnapshots'
import {
  buildInterrupted,
  collectTails,
  INTERRUPTED_VERSION,
  TAIL_LINES,
  parseInterrupted,
  parseTails,
  planReopen,
  type InterruptedSession,
  type SnapLike,
  type TailStore,
} from '../lib/crashRecovery'
import { isTerm, type LastWorkspace, type Pane } from '../stores/workspace'

export const INTERRUPTED_KEY = 'ccm.workspace.interrupted.v1'
export const TAILS_KEY = 'ccm.workspace.tails.v1'
const TAIL_EVERY_MS = 30_000

function read(key: string): unknown {
  try {
    return JSON.parse(localStorage.getItem(key) ?? 'null')
  } catch {
    return null
  }
}

function write(key: string, value: unknown): void {
  try {
    if (value === null) localStorage.removeItem(key)
    else localStorage.setItem(key, JSON.stringify(value))
  } catch {
    // storage blocked: the list just is not kept
  }
}

const loaded = parseInterrupted(read(INTERRUPTED_KEY))
if (!loaded) write(INTERRUPTED_KEY, null)
export const interrupted = ref<InterruptedSession | null>(loaded)
export const interruptedOpen = ref(false)

export function captureInterrupted(unclean: boolean, last: LastWorkspace | null): boolean {
  const tails = parseTails(read(TAILS_KEY))
  write(TAILS_KEY, null)
  const built = buildInterrupted(unclean, last as unknown as SnapLike | null, tails)
  if (!built) return false
  interrupted.value = built
  write(INTERRUPTED_KEY, built)
  return true
}

export function dismissInterrupted(): void {
  interrupted.value = null
  interruptedOpen.value = false
  write(INTERRUPTED_KEY, null)
}

export async function reopenInterrupted(picked: ReadonlySet<string>, open: (snap: LastWorkspace, commands: Record<string, string>, gone: Set<string>) => void): Promise<boolean> {
  const session = interrupted.value
  if (!session) return false
  const plan = planReopen(session, picked)
  if (!plan) return false
  const gone = await goneDirs(plan.snap.panes.filter((p) => p.home && p.cwd).map((p) => p.cwd!))
  open(plan.snap as unknown as LastWorkspace, plan.commands, gone)
  dismissInterrupted()
  return true
}

let timer = 0
let lastWritten = ''

export function startTailWriter(panes: () => readonly Pane[]): void {
  if (timer) return
  const tick = (): void => {
    const keys = panes()
      .filter((p) => isTerm(p) && p.state === 'running')
      .map((p) => p.key)
    if (!keys.length || shareOn.value) {
      if (lastWritten) {
        lastWritten = ''
        write(TAILS_KEY, null)
      }
      return
    }
    const tails = collectTails(keys, (key, rows) => snapshotOf(key, rows).split('\n').slice(-Math.min(rows, TAIL_LINES)))
    const body = JSON.stringify(tails)
    if (body === lastWritten) return
    lastWritten = body
    const store: TailStore = { v: INTERRUPTED_VERSION, at: new Date().toISOString(), tails }
    write(TAILS_KEY, store)
  }
  window.addEventListener('pagehide', () => write(TAILS_KEY, null))
  timer = window.setInterval(() => {
    if (typeof requestIdleCallback === 'function') requestIdleCallback(tick, { timeout: 5_000 })
    else tick()
  }, TAIL_EVERY_MS)
}
