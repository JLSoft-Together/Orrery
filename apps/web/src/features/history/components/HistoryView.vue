<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import InfoHint from '../../../core/components/InfoHint.vue'
import { FileDown, Play } from 'lucide-vue-next'
import { useActiveInterval } from '../../../core/composables/usePageActive'
import { desktop, hasTerminals } from '../../../core/lib/desktop'
import { compactNumber, duration, formatCost, relativeTime, shortPath, now } from '../../../core/lib/format'
import { modelLabel } from '../../../core/lib/model'
import { useConnectionStore } from '../../../app/stores/connection'
import { useExtrasStore } from '../../../core/stores/extras'
import { useHistoryStore } from '../stores/history'
import { usePromptSearchStore } from '../stores/promptSearch'
import { filterSessions, resumeState } from '../lib/resumeAction'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { useUiStore } from '../../../core/stores/ui'
import { useWorkspaceStore } from '../../workspace/stores/workspace'
import { useForkMenu } from '../../workspace/composables/useForkMenu'
import ContextMenu from '../../../core/components/ui/ContextMenu.vue'
import ArtImage from '../../../core/components/ArtImage.vue'
import OriginChips from '../../../core/components/OriginChips.vue'
import { countByOrigin, filterByOrigin, originOf } from '../../../core/lib/sessionOrigin'
import { useOriginFilterStore } from '../../../core/stores/originFilter'
import Pager from '../../../core/components/Pager.vue'
import HistoryStats from './HistoryStats.vue'
import ResumeNote from './ResumeNote.vue'
import PromptSearchCard from './PromptSearchCard.vue'

const { t, locale } = useI18n()
const history = useHistoryStore()
const promptSearch = usePromptSearchStore()
const connection = useConnectionStore()
const extras = useExtrasStore()
const ui = useUiStore()
const terminals = useTerminalsStore()
const workspace = useWorkspaceStore()
const forkMenu = useForkMenu()
const origin = useOriginFilterStore()

const PAGE_SIZE = 20

const promptSearchCard = ref<InstanceType<typeof PromptSearchCard> | null>(null)

function refresh(): void {
  connection.loadTimeline()
  connection.loadHistory()
  connection.loadHeatmap()
}

onMounted(() => {
  refresh()
  void nextTick(() => promptSearchCard.value?.focus())
})
// Open segments grow with the clock locally; the poll only picks up new lanes and closed segments.
useActiveInterval(() => connection.loadTimeline(), 30_000)

// The palette can fire before this view mounts (view switch) or while it is already open.
watch(
  () => ui.promptSearchFocus,
  (want) =>
    want &&
    nextTick(() => {
      promptSearchCard.value?.focus()
      ui.promptSearchFocus = false
    }),
  { immediate: true },
)
watch(
  () => connection.state,
  (s) => s === 'connected' && refresh(),
)

const query = computed({
  get: () => promptSearch.query,
  set: (v: string) => (promptSearch.query = v),
})
const page = ref(0)
const dateFormat = computed(() => new Intl.DateTimeFormat(locale.value, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit', hour12: false }))

const originCounts = computed(() => countByOrigin(history.sessions, origin.purgedBefore))
const filtered = computed(() => filterSessions(filterByOrigin(history.sessions, origin.history, origin.purgedBefore), query.value))
const pages = computed(() => Math.max(1, Math.ceil(filtered.value.length / PAGE_SIZE)))
watch([query, () => origin.history], () => (page.value = 0))
watch(pages, (n) => page.value > n - 1 && (page.value = n - 1))

const rows = computed(() =>
  filtered.value.slice(page.value * PAGE_SIZE, (page.value + 1) * PAGE_SIZE).map((r) => ({
    ...r,
    machine: originOf(r) === 'machine',
    ended: Number.isFinite(Date.parse(r.endedAt)) ? dateFormat.value.format(Date.parse(r.endedAt)) : '-',
    endedAgo: relativeTime(r.endedAt, locale.value, now.value) ?? '',
    ran: r.startedAt ? (duration(r.startedAt, Date.parse(r.endedAt)) ?? '-') : '-',
    tokens: compactNumber(r.inputTokens + r.outputTokens),
    model: r.model ? (modelLabel(r.model, undefined, extras.modelNames) ?? r.model) : '-',
    work: r.workingMs ? (duration(new Date(0).toISOString(), r.workingMs) ?? '') : '',
    wait: r.waitingMs ? (duration(new Date(0).toISOString(), r.waitingMs) ?? '') : '',
    cost: r.costUsd !== undefined ? formatCost(r.costUsd, locale.value) : '-',
  })),
)
const openPane = (id: string) => workspace.panes.find((p) => p.agentSessionId === id && (p.state === 'running' || p.state === 'starting'))

const liveTerminal = (id: string) => terminals.list.find((tm) => tm.claudeSessionId === id && !tm.endedAt && tm.status !== 'stale')

function stateOf(r: { sessionId?: string; cwd?: string }) {
  const term = r.sessionId ? liveTerminal(r.sessionId) : undefined
  const pane = term ? workspace.panes.find((p) => p.terminalId === term.id) : undefined
  return resumeState({
    hasTerminals,
    sessionId: r.sessionId,
    cwd: r.cwd,
    runningElsewhere: !!term,
    hasOpenPane: !!(r.sessionId && openPane(r.sessionId)),
    paneKey: pane?.key ?? null,
  })
}

function reasonText(r: { sessionId?: string; cwd?: string }): string | null {
  switch (stateOf(r).reason) {
    case 'noTerminals':
      return t('promptSearch.noTerminals')
    case 'noId':
      return t('linksV80.resumeNoId')
    case 'noFolder':
      return t('linksV80.resumeNoFolder')
    case 'running':
      return t('linksV80.resumeRunning')
    default:
      return null
  }
}

function resume(r: { sessionId?: string; cwd?: string }, cwd = r.cwd): void {
  if (!r.sessionId || !cwd || (cwd === r.cwd && stateOf(r).reason)) return
  workspace.resumeSession('claude', cwd, r.sessionId)
  ui.setView('workspace')
}

const choosing = ref<string | null>(null)
async function runAction(r: { id: string; sessionId?: string; cwd?: string }): Promise<void> {
  const action = stateOf(r).action
  if (action === 'goToPane') {
    const term = r.sessionId ? liveTerminal(r.sessionId) : undefined
    const pane = term ? workspace.panes.find((p) => p.terminalId === term.id) : undefined
    if (!pane) return
    workspace.activate(pane.key)
    ui.setView('workspace')
    return
  }
  if (action !== 'chooseFolder' || !desktop?.pickFolder || choosing.value) return
  choosing.value = r.id
  try {
    const dir = await desktop.pickFolder(workspace.recentDirs[0])
    if (dir) resume(r, dir)
  } finally {
    choosing.value = null
  }
}

const rangeLabel = computed(() => {
  const total = filtered.value.length
  const from = page.value * PAGE_SIZE + 1
  return t('projects.range', { from: Math.min(from, total), to: Math.min(total, from + PAGE_SIZE - 1), total })
})
</script>

<template>
  <main class="mx-auto w-full max-w-[1560px] flex-1 px-4 py-5 sm:px-6 sm:py-6">
    <div class="flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
      <div class="min-w-0">
        <h2 class="text-2xl font-semibold tracking-tight">{{ t('history.title') }}</h2>
        <p class="mt-1 max-w-[70ch] text-sm text-ink-muted">{{ t('history.subtitle') }}</p>
      </div>
      <button
        type="button"
        class="ccm-btn ccm-btn-primary"
        @click="ui.openRecap()"
      >
        <FileDown :size="14" aria-hidden="true" />{{ t('recap.open') }}
      </button>
    </div>

    <section id="prompt-search" aria-labelledby="prompt-search-title" class="mt-4">
      <h3 id="prompt-search-title" class="sr-only">{{ t('promptSearch.title') }}</h3>
      <PromptSearchCard ref="promptSearchCard" />
    </section>

    <section aria-labelledby="ended-title" class="mist-card mt-6 rounded-card bg-surface shadow-card">
      <div class="flex flex-wrap items-center justify-between gap-3 border-b border-line px-4 py-3 sm:px-5">
        <div class="min-w-0">
          <h3 id="ended-title" class="inline-flex items-center gap-1 font-semibold">{{ t('history.ended') }}<InfoHint :text="t('history.endedHint')" :what="t('history.ended')" /></h3>
        </div>
        <OriginChips v-model="origin.history" :counts="history.loaded ? originCounts : null" allow-purge />
      </div>
      <p v-if="!history.loaded" class="px-5 py-8 text-center text-sm text-ink-muted">{{ t('history.loading') }}</p>
      <div v-else-if="!rows.length" class="flex flex-col items-center gap-3 px-5 py-8 text-center">
        <ArtImage :name="query ? 'empty-project-search' : 'empty-history'" class="w-40 max-w-full" />
        <p class="text-sm text-ink-muted">{{ query ? t('history.noMatch') : t('history.empty') }}</p>
        <button v-if="query" type="button" class="ccm-btn" data-history-empty-action @click="query = ''; promptSearch.query = ''">{{ t('pagesV79.history.clearSearch') }}</button>
        <button v-else type="button" class="ccm-btn" data-history-empty-action @click="ui.setView('workspace')">{{ t('pagesV79.history.openWorkspace') }}</button>
      </div>
      <div v-else class="overflow-x-auto">
        <table class="w-full table-fixed text-sm">
          <colgroup>
            <col class="w-auto" />
            <col class="w-36" />
            <col class="hidden w-24 md:table-column" />
            <col class="hidden w-36 lg:table-column" />
            <col class="w-24" />
            <col class="hidden w-36 sm:table-column" />
            <col class="hidden w-20 md:table-column" />
            <col class="w-28" />
          </colgroup>
          <thead class="text-left text-xs text-ink-muted">
            <tr class="border-b border-line">
              <th scope="col" class="px-4 py-2 font-medium sm:px-5">{{ t('history.col.session') }}</th>
              <th scope="col" class="px-3 py-2 font-medium">{{ t('history.col.ended') }}</th>
              <th scope="col" class="hidden px-3 py-2 font-medium md:table-cell">{{ t('history.col.ran') }}</th>
              <th scope="col" class="hidden px-3 py-2 font-medium lg:table-cell">{{ t('history.col.model') }}</th>
              <th scope="col" class="px-3 py-2 text-right font-medium">{{ t('history.col.tokens') }}</th>
              <th scope="col" class="hidden px-3 py-2 font-medium sm:table-cell">{{ t('history.col.time') }}</th>
              <th scope="col" class="hidden px-3 py-2 text-right font-medium md:table-cell">{{ t('history.col.cost') }}</th>
              <th scope="col" class="px-3 py-2"><span class="sr-only">{{ t('linksV80.resume') }}</span></th>
            </tr>
          </thead>
          <TransitionGroup tag="tbody" name="ccm-list" class="ccm-list-inflow relative divide-y divide-line">
            <tr v-for="r in rows" :key="r.id" class="group/row align-top" :class="r.machine ? 'opacity-60' : ''" :data-origin="r.machine ? 'machine' : 'mine'" @contextmenu="forkMenu.open($event, { preset: 'claude', cwd: r.cwd, sessionId: r.sessionId, title: r.title })">
              <td class="min-w-0 px-4 py-2.5 sm:px-5">
                <p class="truncate font-medium" :title="r.title"><span v-if="r.machine" class="mr-1.5 rounded-inner bg-fill px-1.5 text-2xs font-normal text-ink-muted">{{ t('originV121.machine') }}</span>{{ r.title }}</p>
                <p class="truncate font-mono text-2xs text-ink-faint" :title="r.cwd">
                  {{ shortPath(r.cwd) }}<template v-if="r.gitBranch">, {{ r.gitBranch }}</template>
                </p>
                <ResumeNote
                  v-if="reasonText(r) && stateOf(r).action"
                  :reason="reasonText(r)!"
                  :action="stateOf(r).action"
                  :busy="choosing === r.id"
                  @run="runAction(r)"
                />
              </td>
              <td class="px-3 py-2.5 tabular">
                <p class="truncate">{{ r.ended }}</p>
                <p class="truncate text-2xs text-ink-faint">{{ r.endedAgo }}</p>
              </td>
              <td class="hidden px-3 py-2.5 tabular md:table-cell">{{ r.ran }}</td>
              <td class="hidden truncate px-3 py-2.5 text-ink-muted lg:table-cell" :title="r.model">{{ r.model }}</td>
              <td class="px-3 py-2.5 text-right font-medium tabular">{{ r.tokens }}</td>
              <td class="hidden px-3 py-2.5 text-xs tabular sm:table-cell">
                <span v-if="r.work" class="block text-st-working">{{ t('history.worked', { d: r.work }) }}</span>
                <span v-if="r.wait" class="block text-st-waiting">{{ t('history.waited', { d: r.wait }) }}</span>
                <span v-if="!r.work && !r.wait" class="text-ink-faint">-</span>
              </td>
              <td class="hidden px-3 py-2.5 text-right text-ink-muted tabular md:table-cell">{{ r.cost }}</td>
              <td class="px-3 py-2 text-right">
                <button
                  type="button"
                  class="ccm-btn h-7 gap-1 text-xs transition-opacity duration-(--ccm-dur-fast)"
                  :class="reasonText(r) ? '' : 'opacity-0 group-hover/row:opacity-100 group-focus-within/row:opacity-100 focus-visible:opacity-100'"
                  :disabled="!!reasonText(r)"
                  :title="reasonText(r) ?? t('linksV80.resumeHint')"
                  data-history-resume
                  @click="resume(r)"
                >
                  <Play :size="12" aria-hidden="true" />{{ r.sessionId && openPane(r.sessionId) ? t('linksV80.resumeShow') : t('linksV80.resume') }}
                </button>
              </td>
            </tr>
          </TransitionGroup>
        </table>
      </div>
      <div v-if="pages > 1" class="flex flex-wrap items-center justify-between gap-2 border-t border-line px-4 py-2 text-xs text-ink-muted sm:px-5">
        <span class="tabular">{{ rangeLabel }}</span>
        <Pager v-model="page" :pages="pages" />
      </div>
    </section>

    <ContextMenu
      v-if="forkMenu.state.value"
      :at="forkMenu.state.value.at"
      :entries="forkMenu.entries()"
      :label="t('forkV117.menu')"
      :trigger="forkMenu.state.value.trigger"
      @pick="forkMenu.pick"
      @close="forkMenu.close"
    />

    <HistoryStats />
  </main>
</template>
