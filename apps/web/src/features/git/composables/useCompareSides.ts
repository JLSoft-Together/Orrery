import { computed, ref, shallowRef, type Ref } from 'vue'
import type { PtyWorktree } from '@ccm/shared'
import { changesStatus, wtCompare, type WtCompare } from '../../../core/lib/preview'
import { useAgentsStore } from '../../../core/stores/agents'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { PtyConnection } from '../../workspace/lib/ptyClient'
import { useWorkspaceStore, workCwd, type Pane } from '../../workspace/stores/workspace'
import { costOf, elapsedOf, isAgentPane, sideLetter, sideStat, sumTokens, worktreeOf, type SideFacts, type TestOutcome } from '../lib/agentCompare'

export interface CompareSide {
  key: string
  letter: string
  pane: Pane
  cwd: string
  wt: PtyWorktree
  cmp: WtCompare | null
  uncommitted: number | null
}

export function useCompareSides(picked: Ref<string[]>) {
  const workspace = useWorkspaceStore()
  const terminals = useTerminalsStore()
  const agents = useAgentsStore()

  const worktrees = shallowRef<PtyWorktree[]>([])
  const listError = ref(false)
  const loading = ref(false)
  const cmps = ref<Record<string, WtCompare>>({})
  const dirty = ref<Record<string, number | null>>({})

  const paneOf = (key: string): Pane | undefined => workspace.panes.find((p) => p.key === key)

  const candidates = computed(() =>
    workspace.panes.filter((p) => isAgentPane(p) && worktreeOf(workCwd(p), worktrees.value)).map((p) => ({ pane: p, wt: worktreeOf(workCwd(p), worktrees.value)! })),
  )

  const outside = computed(() => picked.value.map(paneOf).filter((p): p is Pane => !!p && !candidates.value.some((c) => c.pane.key === p.key)))

  const sides = computed<CompareSide[]>(() => {
    const out: CompareSide[] = []
    for (const key of picked.value) {
      const hit = candidates.value.find((c) => c.pane.key === key)
      const cwd = hit && workCwd(hit.pane)
      if (!hit || !cwd) continue
      out.push({ key, letter: sideLetter(out.length), pane: hit.pane, cwd, wt: hit.wt, cmp: cmps.value[hit.wt.path] ?? null, uncommitted: dirty.value[hit.wt.path] ?? null })
    }
    return out
  })

  async function loadList(): Promise<void> {
    const first = picked.value.map(paneOf).find((p) => p && workCwd(p))
    const cwd = first && workCwd(first)
    if (!cwd) return void (listError.value = true)
    loading.value = true
    const reply = await PtyConnection.request({ t: 'wt.list', cwd })
    loading.value = false
    if (reply?.t === 'wt.list' && reply.repo) {
      worktrees.value = reply.worktrees
      listError.value = false
    } else listError.value = true
  }

  async function loadStats(): Promise<void> {
    const list = sides.value
    if (!list.length) return
    loading.value = true
    await Promise.all(
      list.map(async (s) => {
        const [cmp, status] = await Promise.all([wtCompare(s.cwd, s.wt.branch!), changesStatus(s.wt.path)])
        cmps.value = { ...cmps.value, [s.wt.path]: cmp }
        dirty.value = { ...dirty.value, [s.wt.path]: status.ok && !status.truncated ? status.entries.length : null }
      }),
    )
    loading.value = false
  }

  async function refresh(): Promise<void> {
    await loadList()
    await loadStats()
  }

  function facts(tests: Record<string, TestOutcome>): SideFacts[] {
    return sides.value.map((s) => {
      const term = s.pane.terminalId ? terminals.byId[s.pane.terminalId] : undefined
      return {
        key: s.key,
        stat: sideStat(s.cmp, s.uncommitted),
        elapsedMs: term ? elapsedOf(term.startedAt, term.endedAt ?? term.lastActivityAt) : null,
        tokens: term ? sumTokens(agents.byTerminal[term.id]) : null,
        costUsd: costOf(term?.costUsd),
        test: tests[s.key] ?? null,
      }
    })
  }

  return { worktrees, candidates, outside, sides, listError, loading, refresh, loadStats, facts }
}
