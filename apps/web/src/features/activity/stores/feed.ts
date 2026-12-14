import { defineStore } from 'pinia'
import { computed, ref, shallowRef, watch } from 'vue'
import type { ActivityEvent, TerminalSession, TerminalStatus, ToolSpan } from '@ccm/shared'
import { useTerminalsStore } from '../../../core/stores/terminals'
import {
  FEED_MAX,
  FEED_PAGE,
  activityKind,
  activityLabel,
  clip,
  countByChip,
  describe,
  facets,
  filterRows,
  isEditSpan,
  isErrorDupe,
  mergeEdit,
  pushRow,
  relabelAsked,
  rowOf,
  transitionKind,
  type FeedAgent,
  type FeedChip,
  type FeedRow,
} from '../lib/feed'

const SPAN_SEEN_MAX = 2000

export const useActivityFeedStore = defineStore('activityFeed', () => {
  const terminals = useTerminalsStore()
  const rows = shallowRef<FeedRow[]>([])
  const open = ref(false)
  const chip = ref<FeedChip>('all')
  const project = ref('')
  const agent = ref<'' | FeedAgent>('')
  const limit = ref(FEED_PAGE)
  const lastStatus = new Map<string, TerminalStatus>()
  const seenSpans = new Set<string>()
  const seenId = ref(0)
  let nextId = 1

  const filtered = computed(() => filterRows(rows.value, { chip: chip.value, project: project.value, agent: agent.value }))
  const shown = computed(() => filtered.value.slice(0, limit.value))
  const hasMore = computed(() => filtered.value.length > limit.value)
  const options = computed(() => facets(rows.value))
  const counts = computed(() => countByChip(rows.value))
  const unseen = computed(() => {
    if (open.value) return 0
    let n = 0
    for (const r of rows.value) {
      if (r.id <= seenId.value) break
      if (r.kind === 'asked' || r.kind === 'error') n++
    }
    return n
  })
  watch(open, () => {
    seenId.value = nextId - 1
  })

  function seed(list: readonly TerminalSession[]): void {
    lastStatus.clear()
    for (const t of list) lastStatus.set(t.id, t.status)
  }

  function observe(ids: Iterable<string>): void {
    let next = rows.value
    const now = Date.now()
    for (const id of ids) {
      const t = terminals.byId[id]
      if (!t) continue
      const prev = lastStatus.get(id)
      lastStatus.set(id, t.status)
      const kind = transitionKind(prev, t.status)
      if (!kind) {
        if (t.status === 'waiting' && t.waitingFor) next = relabelAsked(next, id, clip(t.waitingFor)) ?? next
        continue
      }
      const label = kind === 'asked' && t.waitingFor ? clip(t.waitingFor) : ''
      next = pushRow(next, rowOf({ id: nextId++, at: now, kind, label, ...describe(t) }))
    }
    if (next !== rows.value) rows.value = next
  }

  function ingestActivity(batch: readonly ActivityEvent[]): void {
    let next = rows.value
    for (const e of batch) {
      const kind = activityKind(e.kind)
      if (!kind || !e.terminalId) continue
      const at = Date.parse(e.at) || Date.now()
      if (isErrorDupe(next, e.terminalId, at)) continue
      const t = terminals.byId[e.terminalId]
      const base = t ? describe(t) : { terminalId: e.terminalId, project: '', agent: 'claude' as const, cwd: '' }
      next = pushRow(next, rowOf({ id: nextId++, at, kind, label: activityLabel(e), ...base }))
    }
    if (next !== rows.value) rows.value = next
  }

  function ingestSpans(spans: readonly ToolSpan[]): void {
    let next = rows.value
    for (const s of spans) {
      if (!isEditSpan(s) || seenSpans.has(s.id)) continue
      seenSpans.add(s.id)
      if (seenSpans.size > SPAN_SEEN_MAX) seenSpans.delete(seenSpans.values().next().value as string)
      const t = terminals.byId[s.terminalId]
      const base = t ? describe(t) : { terminalId: s.terminalId, project: '', agent: 'claude' as const, cwd: '' }
      next = mergeEdit(next, { id: nextId++, ...base }, s.path, Date.parse(s.end!) || Date.now(), FEED_MAX)
    }
    if (next !== rows.value) rows.value = next
  }

  function forget(id: string): void {
    lastStatus.delete(id)
  }

  function show(at: FeedChip = chip.value): void {
    chip.value = at
    open.value = true
  }

  function setChip(next: FeedChip): void {
    chip.value = next
    limit.value = FEED_PAGE
  }

  function setProject(next: string): void {
    project.value = next
    limit.value = FEED_PAGE
  }

  function setAgent(next: '' | FeedAgent): void {
    agent.value = next
    limit.value = FEED_PAGE
  }

  function more(): void {
    limit.value += FEED_PAGE
  }

  function clear(): void {
    rows.value = []
  }

  return { rows, open, chip, project, agent, filtered, shown, hasMore, options, counts, unseen, seed, observe, ingestActivity, ingestSpans, forget, show, setChip, setProject, setAgent, more, clear }
})
