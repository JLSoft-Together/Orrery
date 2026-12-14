import { computed, ref } from 'vue'
import { snapshotOf } from '../../workspace/lib/paneSnapshots'
import { useWorkspaceStore } from '../../workspace/stores/workspace'
import { waitShellResult } from '../lib/checklist'
import { cleanCmd, testOutcome, trimLog, type TestOutcome } from '../lib/agentCompare'

const SNAPSHOT_ROWS = 200
const CTRL_C = '\u0003'

type Why = 'done' | 'timeout' | 'stopped'

interface LiveRun {
  pane: string
  end: (why: Why) => void
}

export function useCompareTests() {
  const workspace = useWorkspaceStore()
  const results = ref<Record<string, TestOutcome>>({})
  const live = new Map<string, LiveRun>()
  const running = computed(() => Object.values(results.value).some((r) => r.state === 'running'))

  const interrupt = (paneKey: string): void => {
    if (workspace.panes.some((p) => p.key === paneKey)) workspace.update(paneKey, { typeKeys: CTRL_C })
  }

  async function runOne(key: string, dir: string, cmd: string, timeoutMs: number): Promise<void> {
    const started = Date.now()
    const pane = workspace.runScript(dir, cmd)
    results.value = { ...results.value, [key]: { state: 'running', code: null, ms: null, log: '' } }
    let why: Why = 'done'
    let settle: (v: null) => void = () => undefined
    const ended = new Promise<null>((resolve) => (settle = resolve))
    const end = (reason: Why): void => {
      why = reason
      interrupt(pane.key)
      settle(null)
    }
    const timer = setTimeout(() => end('timeout'), timeoutMs)
    live.set(key, { pane: pane.key, end })
    const res = await Promise.race([waitShellResult(() => workspace.panes, pane.key), ended])
    clearTimeout(timer)
    live.delete(key)
    const shell = workspace.panes.find((p) => p.key === pane.key)?.shellLast
    const log = trimLog(snapshotOf(pane.key, SNAPSHOT_ROWS))
    results.value = { ...results.value, [key]: testOutcome(res ? { code: res.code, ms: shell?.ms } : null, why, started, Date.now(), log) }
  }

  function run(targets: readonly { key: string; dir: string }[], rawCmd: string, timeoutMin: number): void {
    const cmd = cleanCmd(rawCmd)
    if (!cmd) return
    for (const t of targets) if (!live.has(t.key)) void runOne(t.key, t.dir, cmd, timeoutMin * 60_000)
  }

  function stop(key?: string): void {
    for (const [k, r] of [...live]) if (!key || k === key) r.end('stopped')
  }

  return { results, running, run, stop }
}
