import { effectScope, nextTick, ref } from 'vue'
import { useGitLog } from '../features/git/composables/useGitLog'
import { server, type LogServerInput } from './gitLogServer'

export interface LogStep {
  op: string
  [k: string]: unknown
}

export interface LogScenarioInput extends LogServerInput {
  cwd: string
  now: number
  steps: LogStep[]
}

const flush = async (): Promise<void> => {
  for (let r = 0; r < 3; r++) {
    for (let i = 0; i < 6; i++) await nextTick()
    await new Promise((res) => setTimeout(res, 0))
  }
}

export async function gitLogScenario(input: LogScenarioInput): Promise<unknown[]> {
  server.input = JSON.parse(JSON.stringify({ refs: input.refs, total: input.total, size: input.size, detailFail: input.detailFail ?? [] })) as LogServerInput
  server.calls = []
  server.fail = 0
  server.refsFail = null
  server.hold = false
  server.held = null
  server.listeners = []
  const cwd = ref(input.cwd)
  const active = ref(true)
  const scope = effectScope()
  const log = scope.run(() => useGitLog(() => cwd.value, () => active.value, { debounceMs: 0, now: () => input.now }))!
  const out: unknown[] = []
  const snap = (result: unknown) => {
    const d = log.detail.value as { ok?: boolean; hash?: string; error?: string } | null
    out.push({
      result,
      calls: server.calls.splice(0),
      root: log.root.value,
      error: log.error.value,
      pageError: log.pageError.value,
      filters: JSON.parse(JSON.stringify(log.filters.value)) as unknown,
      commits: log.commits.value.map((c) => c.hash),
      rows: JSON.parse(JSON.stringify(log.rows.value)) as unknown,
      mode: log.mode.value,
      more: log.more.value,
      loading: log.loading.value,
      loadingMore: log.loadingMore.value,
      selected: log.selected.value,
      detail: d ? (d.ok ? d.hash : `!${d.error}`) : null,
      detailLoading: log.detailLoading.value,
      authors: [...log.authors.value],
      refsHead: log.refs.value?.head.hash ?? null,
    })
  }
  await flush()
  snap(null)
  for (const s of input.steps) {
    let result: unknown = null
    switch (s.op) {
      case 'loadMore':
        await log.loadMore()
        break
      case 'setFilters':
        log.setFilters(s.patch as never)
        break
      case 'select':
        log.select((s.hash as string | null) ?? null)
        break
      case 'reveal':
        result = await log.reveal(s.hash as string, (s.maxPages as number | undefined) ?? 10)
        break
      case 'changed':
        for (const l of [...server.listeners]) l({ root: s.root as string })
        break
      case 'active':
        active.value = s.on as boolean
        break
      case 'cwd':
        cwd.value = s.cwd as string
        break
      case 'refsHead':
        ;(server.input.refs as { head: { hash: string } }).head.hash = s.hash as string
        break
      case 'refsFail':
        server.refsFail = (s.error as string | null) ?? null
        break
      case 'failPages':
        server.fail = s.n as number
        break
      case 'hold':
        server.hold = true
        break
      case 'release':
        ;(server.held as (() => void) | null)?.()
        server.held = null
        break
      case 'refresh':
        await log.refreshIfMoved()
        break
      case 'reload':
        await log.reload()
        break
      case 'total':
        server.input.total = s.n as number
        break
    }
    await flush()
    snap(result)
  }
  scope.stop()
  await flush()
  out.push({ calls: server.calls.splice(0) })
  return out
}
