<script setup lang="ts">
import { computed, nextTick, onMounted, ref, shallowRef, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleAlert, CircleCheck, FolderGit2, LoaderCircle, RefreshCw, Trash2, TriangleAlert, X } from 'lucide-vue-next'
import { now, relativeTime } from '../../../core/lib/format'
import { baseName } from '../../../core/lib/preview'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { useConnectionStore } from '../../../app/stores/connection'
import { knownProjects } from '../../disk'
import { useHistoryStore } from '../../history'
import { useRail } from '../../rail'
import { isTerm, useProjectRoots, useWorkspaceStore, workCwd } from '../../workspace'
import { daysSince, sweepEligible, sweepSessions, wtSweepRemove, wtSweepScan, type SweepActivity, type SweepRepo, type SweepRow } from '../lib/gitTools'

const emit = defineEmits<{ close: [] }>()

const { t, locale } = useI18n()
const terminals = useTerminalsStore()
const workspace = useWorkspaceStore()
const history = useHistoryStore()
const connection = useConnectionStore()
const { clusters } = useRail()
const { rootOf } = useProjectRoots()

const card = ref<HTMLElement | null>(null)
const repos = shallowRef<SweepRepo[] | null>(null)
const idleDays = ref(14)
const running = ref<'scan' | 'remove' | null>(null)
const picked = ref(new Set<string>())
const note = ref<{ ok: boolean; lines: string[] } | null>(null)

const roots = computed(() => {
  const sessionRoots = terminals.list.filter((x) => x.cwd).map((x) => rootOf(x.cwd!) ?? x.cwd!)
  return knownProjects(clusters.value, sessionRoots)
})

const eligible = computed(() => sweepEligible(repos.value ?? []))
const blocked = computed(() => (repos.value ?? []).flatMap((r) => r.worktrees.filter((w) => !w.eligible)))
const chosen = computed(() => eligible.value.filter((w) => picked.value.has(w.path)))

function activity(): SweepActivity {
  const live: string[] = []
  for (const s of terminals.list) if (s.cwd && s.status !== 'stale' && !s.endedAt) live.push(s.cwd)
  const busy: string[] = []
  for (const p of workspace.panes) {
    const cwd = isTerm(p) ? workCwd(p) : (p.root ?? p.cwd)
    if (cwd) busy.push(cwd)
    if (p.liveCwd) busy.push(p.liveCwd)
  }
  return { sessions: sweepSessions(history.sessions, live, Date.now()), busy: busy.slice(0, 500) }
}

async function historyReady(): Promise<void> {
  if (history.loaded) return
  connection.loadHistory()
  await new Promise<void>((done) => {
    const timer = setTimeout(() => {
      stop()
      done()
    }, 4000)
    const stop = watch(
      () => history.loaded,
      (v) => {
        if (!v) return
        clearTimeout(timer)
        stop()
        done()
      },
    )
  })
}

async function scan(): Promise<void> {
  if (running.value || !roots.value.length) return
  running.value = 'scan'
  try {
    await historyReady()
    const r = await wtSweepScan(roots.value, activity())
    if (r.ok) {
      repos.value = r.repos
      idleDays.value = r.idleDays
      picked.value = new Set(sweepEligible(r.repos).map((w) => w.path))
    } else note.value = { ok: false, lines: [t(`v117git.sweep.error.${errKey(r.error)}`)] }
  } finally {
    running.value = null
  }
}

const ERRORS = new Set(['cancelled', 'nothing', 'busy', 'denied', 'invalid'])
const errKey = (e: string): string => (ERRORS.has(e) ? e : 'failed')

async function remove(): Promise<void> {
  if (running.value || !chosen.value.length) return
  running.value = 'remove'
  note.value = null
  let rescan = false
  try {
    const r = await wtSweepRemove(
      chosen.value.map((w) => w.path),
      activity(),
    )
    if (!r.ok) {
      note.value = { ok: false, lines: [t(`v117git.sweep.error.${errKey(r.error)}`)] }
      rescan = r.error === 'nothing'
      return
    }
    const removed = r.results.filter((x) => x.removed)
    const lines = [t('v117git.sweep.done', { n: removed.length })]
    for (const x of r.results) {
      const row = eligible.value.find((w) => w.path === x.path)
      if (!x.removed) lines.push(t('v117git.sweep.rowFailed', { path: x.path, detail: x.error === 'changed' ? t('v117git.sweep.changed') : (x.detail ?? x.error ?? '') }))
      else if (x.branch === 'kept') lines.push(t('v117git.sweep.branchKept', { branch: row?.branch ?? '', detail: x.detail ?? '' }))
    }
    note.value = { ok: removed.length === r.results.length, lines }
    rescan = true
  } finally {
    running.value = null
  }
  if (rescan) await scan()
}

function toggle(path: string): void {
  const next = new Set(picked.value)
  if (!next.delete(path)) next.add(path)
  picked.value = next
}

const when = (at: number | null | undefined): string => (at ? (relativeTime(at, locale.value, now.value) ?? '') : '')
const nameOf = (w: SweepRow): string => `${baseName(w.root)}/${w.branch ?? t('v117git.sweep.detached')}`
const idleOf = (w: SweepRow): number | null => w.idleDays ?? daysSince(w.lastSession, Date.now())

function onKey(e: KeyboardEvent): void {
  if (e.key !== 'Escape' || running.value === 'remove') return
  e.preventDefault()
  e.stopPropagation()
  emit('close')
}

onMounted(async () => {
  await nextTick()
  card.value?.focus()
  await scan()
})
</script>

<template>
  <Teleport to="body">
    <div class="fixed inset-0 z-50 grid place-items-center ccm-scrim p-4" data-sweep-layer @pointerdown.self="running !== 'remove' && emit('close')" @keydown="onKey">
      <div
        ref="card"
        tabindex="-1"
        class="ccm-sheet flex h-[min(84vh,680px)] w-[min(94vw,760px)] flex-col overflow-hidden outline-none"
        role="dialog"
        aria-modal="true"
        :aria-label="t('v117git.sweep.title')"
        data-wt-sweep
      >
        <header class="flex h-11 shrink-0 items-center gap-2 border-b border-line pr-1.5 pl-3">
          <FolderGit2 :size="14" class="shrink-0 text-ink-muted" aria-hidden="true" />
          <h2 class="min-w-0 truncate text-sm font-semibold text-ink">{{ t('v117git.sweep.title') }}</h2>
          <span class="shrink-0 rounded-full bg-fill px-1.5 text-2xs text-ink-muted" data-sweep-dry>{{ t('v117git.sweep.dryRun') }}</span>
          <span class="flex-1" />
          <button type="button" class="ccm-btn shrink-0" :disabled="!!running || !roots.length" data-sweep-rescan @click="scan">
            <RefreshCw :size="13" :class="running === 'scan' ? 'ccm-spin' : ''" aria-hidden="true" />{{ t('v117git.sweep.rescan') }}
          </button>
          <button type="button" class="ccm-btn-plain shrink-0" :title="t('v117git.sweep.close')" :aria-label="t('v117git.sweep.close')" :disabled="running === 'remove'" @click="emit('close')">
            <X :size="14" aria-hidden="true" />
          </button>
        </header>

        <p class="shrink-0 border-b border-line px-3 py-2 text-2xs leading-relaxed text-ink-faint">{{ t('v117git.sweep.hint', { days: idleDays }) }}</p>

        <div v-if="note" class="flex shrink-0 items-start gap-2 border-b border-line px-3 py-2 text-2xs leading-relaxed" :class="note.ok ? 'text-success' : 'text-warning'" :role="note.ok ? 'status' : 'alert'" data-sweep-note>
          <component :is="note.ok ? CircleCheck : CircleAlert" :size="13" class="mt-px shrink-0" aria-hidden="true" />
          <span class="min-w-0 flex-1 break-words"><span v-for="(l, i) in note.lines" :key="i" class="block">{{ l }}</span></span>
        </div>

        <div class="ccm-scroll min-h-0 flex-1 overflow-y-auto px-3 py-2 text-xs">
          <p v-if="!roots.length" class="py-6 text-center text-ink-muted" data-sweep-empty>{{ t('v117git.sweep.noProjects') }}</p>
          <p v-else-if="!repos && running === 'scan'" class="flex items-center justify-center gap-2 py-6 text-ink-muted" role="status"><LoaderCircle :size="13" class="ccm-spin" aria-hidden="true" />{{ t('v117git.sweep.scanning') }}</p>
          <template v-else-if="repos">
            <div v-if="!eligible.length" class="flex flex-col items-center gap-1 py-6 text-center" data-sweep-nothing>
              <CircleCheck :size="18" class="text-success" aria-hidden="true" />
              <p class="text-sm font-semibold text-ink">{{ t('v117git.sweep.nothing') }}</p>
              <p class="text-2xs text-ink-muted">{{ t('v117git.sweep.nothingHint') }}</p>
            </div>
            <ul v-else class="divide-y divide-line rounded-inner border border-line">
              <li v-for="w in eligible" :key="w.path" class="flex min-w-0 items-start gap-2 px-2 py-1.5" :data-sweep-row="w.path">
                <input
                  type="checkbox"
                  class="mt-0.5 size-4 shrink-0 cursor-pointer accent-accent"
                  :checked="picked.has(w.path)"
                  :disabled="!!running"
                  :aria-label="nameOf(w)"
                  data-sweep-pick
                  @change="toggle(w.path)"
                />
                <div class="min-w-0 flex-1">
                  <div class="flex min-w-0 flex-wrap items-center gap-1.5">
                    <span class="min-w-0 truncate font-medium text-ink" :title="w.path">{{ nameOf(w) }}</span>
                    <span class="inline-flex shrink-0 items-center gap-1 text-2xs text-success"><CircleCheck :size="12" aria-hidden="true" />{{ t('v117git.sweep.mergedInto', { base: w.mergedInto ?? '' }) }}</span>
                    <span class="inline-flex shrink-0 items-center gap-1 text-2xs text-success"><CircleCheck :size="12" aria-hidden="true" />{{ t('v117git.sweep.clean') }}</span>
                    <span v-if="idleOf(w) !== null" class="shrink-0 text-2xs text-ink-muted tabular-nums">{{ t('v117git.sweep.idle', { n: idleOf(w) }) }}</span>
                  </div>
                  <p class="truncate font-mono text-2xs text-ink-faint" :title="w.path">{{ w.path }}</p>
                  <p class="truncate text-2xs text-ink-muted" data-sweep-evidence>
                    <template v-if="w.lastCommit">{{ t('v117git.sweep.lastCommit', { sha: w.lastCommit.sha, when: when(w.lastCommit.at) }) }}, {{ w.lastCommit.subject }}; </template>
                    {{ w.lastSession ? t('v117git.sweep.lastSession', { when: when(w.lastSession) }) : t('v117git.sweep.noSession') }}
                  </p>
                </div>
              </li>
            </ul>
            <details v-if="blocked.length" class="mt-3" data-sweep-blocked>
              <summary class="cursor-pointer py-1 text-2xs text-ink-muted">{{ t('v117git.sweep.others', { n: blocked.length }) }}</summary>
              <ul class="divide-y divide-line rounded-inner border border-line">
                <li v-for="w in blocked" :key="w.path" class="flex min-w-0 flex-wrap items-center gap-1.5 px-2 py-1.5 text-ink-muted" :data-sweep-skip="w.path">
                  <span class="min-w-0 truncate" :title="w.path">{{ nameOf(w) }}</span>
                  <span v-for="r in w.reasons" :key="r" class="inline-flex shrink-0 items-center gap-1 text-2xs text-warning" :data-reason="r">
                    <TriangleAlert :size="12" aria-hidden="true" />{{ t(`v117git.sweep.reason.${r}`, { days: idleDays }) }}
                  </span>
                </li>
              </ul>
            </details>
          </template>
        </div>

        <footer class="flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 border-t border-line px-3 py-2">
          <span class="min-w-0 flex-1 text-2xs text-ink-muted tabular-nums" data-sweep-selected>{{ t('v117git.sweep.selected', { n: chosen.length }) }}</span>
          <button type="button" class="ccm-btn shrink-0" :disabled="running === 'remove'" @click="emit('close')">{{ t('v117git.issue.cancel') }}</button>
          <button type="button" class="ccm-btn ccm-btn-danger shrink-0" :disabled="!!running || !chosen.length" data-sweep-delete @click="remove">
            <LoaderCircle v-if="running === 'remove'" :size="13" class="ccm-spin" aria-hidden="true" />
            <Trash2 v-else :size="13" aria-hidden="true" />{{ running === 'remove' ? t('v117git.sweep.deleting') : t('v117git.sweep.delete', { n: chosen.length }) }}
          </button>
        </footer>
      </div>
    </div>
  </Teleport>
</template>
