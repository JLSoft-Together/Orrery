<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { Activity, CircleAlert, CircleCheck, Hand, Pencil, Pin, PinOff, Play, Trash2, X, type LucideIcon } from 'lucide-vue-next'
import { requestChatLive } from '../../../core/lib/chatLive'
import { retireOverlay } from '../../../core/lib/motion'
import { checklist, hasChecklist } from '../../../core/lib/preview'
import { useUiStore } from '../../../core/stores/ui'
import { useRevealInWorkspace } from '../../workspace'
import { CHIPS, FEED_MAX, editNames, groupByMinute, pinText, type FeedChip, type FeedKind, type FeedRow } from '../lib/feed'
import { useActivityFeedStore } from '../stores/feed'

const { t, locale } = useI18n()
const feed = useActivityFeedStore()
const ui = useUiStore()
const reveal = useRevealInWorkspace()
const dialog = ref<HTMLElement | null>(null)
let restoreFocus: HTMLElement | null = null

const ICON: Record<FeedKind, LucideIcon> = { started: Play, done: CircleCheck, asked: Hand, error: CircleAlert, edit: Pencil }
const TONE: Record<FeedKind, string> = {
  started: 'text-st-working',
  done: 'text-st-done',
  asked: 'text-st-waiting',
  error: 'text-st-error',
  edit: 'text-ink-muted',
}

const groups = computed(() => groupByMinute(feed.shown))
const clock = computed(() => new Intl.DateTimeFormat(locale.value, { hour: '2-digit', minute: '2-digit', hour12: false }))
const minuteLabel = (minute: number): string => clock.value.format(minute)
const kindText = (r: FeedRow): string => (r.kind === 'edit' ? t('actFeed.kind.edit', { n: r.paths.length }, r.paths.length) : t(`actFeed.kind.${r.kind}`))
const projectText = (r: FeedRow): string => r.project || t('actFeed.noProject')
const filtered = computed(() => feed.chip !== 'all' || !!feed.project || !!feed.agent)
const pins = ref<Record<number, 'busy' | 'done' | 'fail'>>({})

function close(): void {
  feed.open = false
}

function go(r: FeedRow): void {
  close()
  const pane = reveal.paneOf(r.terminalId)
  if (reveal.show(r.terminalId)) {
    if (pane) requestChatLive(pane.key)
    return
  }
  ui.setView('monitor')
  ui.focusTerminal(r.terminalId)
}

async function pin(r: FeedRow): Promise<void> {
  if (!r.cwd || pins.value[r.id] === 'busy' || pins.value[r.id] === 'done') return
  pins.value = { ...pins.value, [r.id]: 'busy' }
  let ok = false
  try {
    const reply = await checklist(r.cwd, r.cwd, { op: 'add', text: pinText(r, kindText(r)) })
    ok = reply.ok
  } catch {
    ok = false
  }
  pins.value = { ...pins.value, [r.id]: ok ? 'done' : 'fail' }
}

function resetFilters(): void {
  feed.setChip('all')
  feed.setProject('')
  feed.setAgent('')
}

function onChip(e: KeyboardEvent): void {
  const step = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0
  if (!step) return
  e.preventDefault()
  const at = CHIPS.indexOf(feed.chip)
  const next = CHIPS[(at + step + CHIPS.length) % CHIPS.length] as FeedChip
  feed.setChip(next)
  void nextTick(() => dialog.value?.querySelector<HTMLElement>(`[data-activity-chip="${next}"]`)?.focus())
}

function trap(e: KeyboardEvent): void {
  if (e.key === 'Escape') {
    e.preventDefault()
    close()
    return
  }
  if (e.key !== 'Tab' || !dialog.value) return
  const focusables = [...dialog.value.querySelectorAll<HTMLElement>('button:not([disabled]), select')]
  const first = focusables[0]
  const last = focusables.at(-1)
  if (e.shiftKey && document.activeElement === first) {
    e.preventDefault()
    last?.focus()
  } else if (!e.shiftKey && document.activeElement === last) {
    e.preventDefault()
    first?.focus()
  }
}

watch(
  () => feed.open,
  async (open) => {
    if (open) {
      restoreFocus = document.activeElement as HTMLElement | null
      await nextTick()
      dialog.value?.querySelector<HTMLElement>(`[data-activity-chip="${feed.chip}"]`)?.focus()
    } else {
      if (restoreFocus?.isConnected) restoreFocus.focus()
      restoreFocus = null
    }
  },
  { immediate: true },
)
</script>

<template>
  <Teleport to="body">
    <Transition name="ccm-dialog" @before-leave="(el) => retireOverlay(el.firstElementChild!)">
      <div v-if="feed.open" class="ccm-scrim fixed inset-0 z-50 flex items-start justify-center px-3 pt-[6vh] sm:px-4" @mousedown.self="close">
        <div
          ref="dialog"
          role="dialog"
          aria-modal="true"
          aria-labelledby="activity-title"
          class="ccm-sheet flex h-[78vh] w-full max-w-[640px] flex-col overflow-hidden"
          data-activity-dialog
          @keydown="trap"
        >
          <header class="flex shrink-0 items-center gap-2 border-b border-line px-4 py-3">
            <Activity :size="16" class="shrink-0 text-ink-muted" aria-hidden="true" />
            <div class="min-w-0 flex-1">
              <h2 id="activity-title" class="truncate text-sm font-semibold text-ink">{{ t('actFeed.title') }}</h2>
              <p class="truncate text-2xs text-ink-faint tabular">{{ t('actFeed.count', { n: feed.filtered.length }, feed.filtered.length) }}, {{ t('actFeed.limit', { n: FEED_MAX }) }}</p>
            </div>
            <button type="button" class="ccm-btn-plain shrink-0" :disabled="!feed.rows.length" :title="t('actFeed.clear')" :aria-label="t('actFeed.clear')" data-activity-clear @click="feed.clear()">
              <Trash2 :size="14" aria-hidden="true" />
            </button>
            <button type="button" class="ccm-btn-plain shrink-0" :title="t('actFeed.close')" :aria-label="t('actFeed.close')" data-activity-close @click="close">
              <X :size="14" aria-hidden="true" />
            </button>
          </header>

          <div class="flex shrink-0 flex-wrap items-center gap-2 border-b border-line px-4 py-2" role="group" :aria-label="t('actFeed.filters')">
            <div class="ccm-seg inline-flex max-w-full gap-0.5 overflow-x-auto rounded-control p-0.5" role="radiogroup" :aria-label="t('actFeed.filters')" @keydown="onChip">
              <button
                v-for="c in CHIPS"
                :key="c"
                type="button"
                role="radio"
                :aria-checked="feed.chip === c"
                :tabindex="feed.chip === c ? 0 : -1"
                :data-activity-chip="c"
                class="inline-flex h-6 shrink-0 cursor-pointer items-center gap-1.5 rounded-inner px-2 text-2xs font-medium whitespace-nowrap transition-colors duration-(--ccm-dur-fast) ease-out-quint"
                :class="feed.chip === c ? 'ccm-seg-thumb ccm-seg-on' : 'text-ink-muted hover:text-ink'"
                @click="feed.setChip(c)"
              >
                {{ t(`actFeed.chip.${c}`) }}
                <span class="tabular text-ink-faint">{{ feed.counts[c] }}</span>
              </button>
            </div>
            <select :value="feed.project" class="ccm-field w-auto max-w-[170px] cursor-pointer text-xs" :aria-label="t('actFeed.project')" data-activity-project @change="feed.setProject(($event.target as HTMLSelectElement).value)">
              <option value="">{{ t('actFeed.allProjects') }}</option>
              <option v-for="p in feed.options.projects" :key="p" :value="p">{{ p }}</option>
            </select>
            <select :value="feed.agent" class="ccm-field w-auto cursor-pointer text-xs" :aria-label="t('actFeed.agent')" data-activity-agent @change="feed.setAgent(($event.target as HTMLSelectElement).value as '' | 'claude' | 'codex' | 'deepseek')">
              <option value="">{{ t('actFeed.allAgents') }}</option>
              <option v-for="a in feed.options.agents" :key="a" :value="a">{{ t(`actFeed.agentName.${a}`) }}</option>
            </select>
          </div>

          <div class="ccm-scroll min-h-0 flex-1 overflow-y-auto overflow-x-hidden" role="list" :aria-label="t('actFeed.list')" data-activity-list>
            <div v-if="!feed.filtered.length" class="flex h-full flex-col items-center justify-center gap-2 px-6 text-center">
              <p class="text-sm text-ink-muted">{{ filtered && feed.rows.length ? t('actFeed.emptyFiltered') : t('actFeed.empty') }}</p>
              <button v-if="filtered && feed.rows.length" type="button" class="ccm-btn" data-activity-reset @click="resetFilters">{{ t('actFeed.resetFilters') }}</button>
            </div>
            <template v-else>
              <section v-for="g in groups" :key="g.minute" role="group" :aria-label="minuteLabel(g.minute)">
                <h3 class="sticky top-0 z-1 bg-surface px-4 py-1 text-2xs font-medium text-ink-faint tabular">{{ minuteLabel(g.minute) }}</h3>
                <div v-for="r in g.rows" :key="r.id" role="listitem" class="group flex items-start gap-1 px-2" :data-activity-row="r.kind">
                  <button type="button" class="ccm-press flex min-w-0 flex-1 cursor-pointer items-start gap-2.5 rounded-inner px-2 py-1.5 text-left hover:bg-fill focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-accent" :title="t('actFeed.go', { project: projectText(r) })" @click="go(r)">
                    <component :is="ICON[r.kind]" :size="14" class="mt-0.5 shrink-0" :class="TONE[r.kind]" aria-hidden="true" />
                    <span class="min-w-0 flex-1">
                      <span class="flex min-w-0 items-baseline gap-2">
                        <span class="shrink-0 text-xs font-medium" :class="TONE[r.kind]">{{ kindText(r) }}</span>
                        <span class="min-w-0 truncate text-xs text-ink">{{ projectText(r) }}</span>
                        <span class="shrink-0 text-2xs text-ink-faint">{{ t(`actFeed.agentName.${r.agent}`) }}</span>
                      </span>
                      <span v-if="r.kind === 'edit'" class="block truncate text-2xs text-ink-muted">
                        {{ editNames(r).names.join(', ') }}<template v-if="editNames(r).more"> {{ t('actFeed.moreFiles', { n: editNames(r).more }) }}</template>
                      </span>
                      <span v-else-if="r.label" class="block truncate text-2xs text-ink-muted">{{ r.label }}</span>
                    </span>
                  </button>
                  <button
                    v-if="hasChecklist && r.cwd"
                    type="button"
                    class="ccm-btn-plain mt-1 shrink-0 text-ink-faint hover:text-ink"
                    :disabled="pins[r.id] === 'busy' || pins[r.id] === 'done'"
                    :title="pins[r.id] === 'done' ? t('actFeed.pinned') : pins[r.id] === 'fail' ? t('actFeed.pinFailed') : t('actFeed.pin')"
                    :aria-label="pins[r.id] === 'done' ? t('actFeed.pinned') : pins[r.id] === 'fail' ? t('actFeed.pinFailed') : t('actFeed.pin')"
                    data-activity-pin
                    @click="pin(r)"
                  >
                    <component :is="pins[r.id] === 'fail' ? PinOff : Pin" :size="13" :class="pins[r.id] === 'done' ? 'text-st-done' : pins[r.id] === 'fail' ? 'text-st-error' : ''" aria-hidden="true" />
                  </button>
                </div>
              </section>
              <div v-if="feed.hasMore" class="flex justify-center px-4 py-3">
                <button type="button" class="ccm-btn" data-activity-more @click="feed.more()">{{ t('actFeed.showMore', { n: feed.filtered.length - feed.shown.length }) }}</button>
              </div>
            </template>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
