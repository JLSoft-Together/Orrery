<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Clock, Moon, Pause, Play, Scissors, TriangleAlert, X } from 'lucide-vue-next'
import { now } from '../../../core/lib/format'
import { retireOverlay } from '../../../core/lib/motion'
import { formatBytes, spanParts } from '../../resources/lib/resources'
import { useHeavyLoad, type HeavyRow } from '../composables/useHeavyLoad'
import { usePaneInfo } from '../composables/usePaneInfo'
import { estimateXtermMb, HEAVY_PANES, HEAVY_RAM_PCT, idleFor, LEAN_SCROLLBACK, sleepSavedMb, suggestKeys } from '../lib/heavyLoad'
import { useSleepStore } from '../stores/sleep'
import { useWorkspaceStore } from '../stores/workspace'

const emit = defineEmits<{ close: [] }>()

const { t, locale } = useI18n()
const workspace = useWorkspaceStore()
const sleep = useSleepStore()
const info = usePaneInfo()
const load = useHeavyLoad()

const dialog = ref<HTMLElement | null>(null)
const picked = ref<Set<string>>(new Set())
const rows = load.rows

const toggle = (key: string): void => {
  const next = new Set(picked.value)
  if (!next.delete(key)) next.add(key)
  picked.value = next
}
const suggest = (): void => {
  picked.value = new Set(suggestKeys(rows.value, now.value))
}
const clear = (): void => {
  picked.value = new Set()
}

const sleepKeys = computed(() => rows.value.filter((r) => picked.value.has(r.key) && r.sleepable && !r.asleep).map((r) => r.key))
const trimKeys = computed(() => rows.value.filter((r) => picked.value.has(r.key) && !r.lean).map((r) => r.key))
const closeKeys = computed(() => rows.value.filter((r) => picked.value.has(r.key)).map((r) => r.key))
const savedMb = computed(() => sleepSavedMb(rows.value, picked.value))

const ram = (b: number | null): string => (b === null ? t('heavy.noRam') : formatBytes(b, locale.value))

function idleText(row: HeavyRow): { text: string; icon: typeof Play; cls: string } {
  const ms = idleFor(row, now.value)
  if (ms === null) return { text: t('heavy.running'), icon: Play, cls: 'text-st-working' }
  const s = spanParts(ms)
  return { text: s.a === 0 && s.unit === 'min' ? t('heavy.idleNow') : t('heavy.idle', { span: t(`resources.span.${s.unit}`, { a: s.a, b: s.b }) }), icon: Pause, cls: 'text-ink-muted' }
}

function waiting(row: HeavyRow): boolean {
  return info.statusOf(row.pane) === 'waiting'
}

const message = ref('')

function doSleep(): void {
  const keys = sleepKeys.value
  if (!keys.length) return
  sleep.sleep(keys, (k) => estimateXtermMb(sleep.isLean(k), true))
  message.value = t('heavy.sleepDone', { n: keys.length }, keys.length)
  picked.value = new Set()
}

function doTrim(): void {
  const keys = trimKeys.value
  if (!keys.length) return
  sleep.trim(keys)
  message.value = t('heavy.trimDone', { n: keys.length }, keys.length)
}

function doClose(): void {
  const keys = closeKeys.value
  if (!keys.length) return
  emit('close')
  workspace.requestClose(keys, () => true)
}

function onKey(e: KeyboardEvent): void {
  if (e.key === 'Escape') {
    e.preventDefault()
    emit('close')
    return
  }
  if (e.key !== 'Tab' || !dialog.value) return
  const f = [...dialog.value.querySelectorAll<HTMLElement>('button:not([disabled]), input:not([disabled])')]
  const first = f[0]
  const last = f.at(-1)
  if (e.shiftKey && document.activeElement === first) {
    e.preventDefault()
    last?.focus()
  } else if (!e.shiftKey && document.activeElement === last) {
    e.preventDefault()
    first?.focus()
  }
}

const reasonText = computed(() =>
  load.reasons.value.map((r) => {
    if (r === 'ram') return t('heavy.reason.ram', { pct: load.ramPct.value ?? HEAVY_RAM_PCT })
    if (r === 'panes') return t('heavy.reason.panes', { n: HEAVY_PANES })
    return t('heavy.reason.sessions', { size: formatBytes(load.sessionBytes.value, locale.value) })
  }),
)

const restore = document.activeElement as HTMLElement | null
onMounted(async () => {
  await nextTick()
  dialog.value?.querySelector<HTMLElement>('[data-heavy-suggest]')?.focus()
})
function leave(): void {
  emit('close')
}
onBeforeUnmount(() => {
  if (restore?.isConnected) restore.focus()
})
</script>

<template>
  <Teleport to="body">
    <Transition name="ccm-dialog" appear @before-leave="(el) => retireOverlay(el.firstElementChild!)">
      <div class="fixed inset-0 z-50 flex items-start justify-center overflow-y-auto ccm-scrim px-4 py-[8vh]" @mousedown.self="leave">
        <div ref="dialog" role="dialog" aria-modal="true" aria-labelledby="heavy-title" tabindex="-1" class="flex max-h-[84vh] w-full max-w-[720px] min-w-0 flex-col ccm-sheet" data-heavy-dialog @keydown="onKey">
          <div class="flex items-start gap-2 border-b border-line px-5 py-4">
            <TriangleAlert :size="18" class="mt-0.5 shrink-0 text-warning" aria-hidden="true" />
            <div class="mr-auto min-w-0">
              <h2 id="heavy-title" class="text-base font-semibold">{{ t('heavy.title') }}</h2>
              <p v-if="reasonText.length" class="text-2xs text-warning">{{ reasonText.join(' ') }}</p>
              <p class="mt-1 text-xs text-ink-muted">{{ t('heavy.intro') }}</p>
            </div>
            <button type="button" class="ccm-btn-plain" :aria-label="t('heavy.close')" :title="t('heavy.close')" @click="leave"><X :size="16" aria-hidden="true" /></button>
          </div>

          <p v-if="!rows.length" class="px-5 py-6 text-sm text-ink-muted">{{ t('heavy.empty') }}</p>
          <ul v-else class="min-h-0 flex-1 overflow-y-auto px-2 py-2" data-heavy-list>
            <li v-for="row in rows" :key="row.key">
              <label class="flex items-center gap-3 rounded-control px-3 py-2 text-xs transition-colors hover:bg-fill" :class="row.asleep ? 'opacity-60' : 'cursor-pointer'">
                <input type="checkbox" class="size-3.5 shrink-0 accent-(--ccm-accent)" :checked="picked.has(row.key)" :disabled="row.asleep" :aria-label="t('heavy.pick', { name: info.titleOf(row.pane) })" :data-heavy-row="row.key" @change="toggle(row.key)" />
                <span class="min-w-0 flex-1 truncate font-medium text-ink">{{ info.titleOf(row.pane) }}</span>
                <span v-if="row.asleep" class="inline-flex shrink-0 items-center gap-1 text-ink-muted"><Moon :size="11" aria-hidden="true" />{{ t('heavy.asleep') }}</span>
                <span v-else-if="waiting(row)" class="inline-flex shrink-0 items-center gap-1 text-st-waiting"><Clock :size="11" aria-hidden="true" />{{ t('heavy.waiting') }}</span>
                <span v-else class="inline-flex shrink-0 items-center gap-1" :class="idleText(row).cls"><component :is="idleText(row).icon" :size="11" aria-hidden="true" />{{ idleText(row).text }}</span>
                <span v-if="row.lean" class="inline-flex shrink-0 items-center gap-1 text-ink-faint"><Scissors :size="11" aria-hidden="true" />{{ t('heavy.lean', { n: LEAN_SCROLLBACK }) }}</span>
                <span class="w-20 shrink-0 text-right text-ink tabular">{{ ram(row.ramBytes) }}</span>
              </label>
            </li>
          </ul>

          <div class="flex flex-wrap items-center gap-2 border-t border-line px-5 py-3">
            <button type="button" class="ccm-btn" data-heavy-suggest @click="suggest">{{ t('heavy.suggest') }}</button>
            <button type="button" class="ccm-btn-plain" :disabled="!picked.size" @click="clear">{{ t('heavy.clear') }}</button>
            <p class="min-w-0 flex-1 text-2xs text-ink-muted tabular" role="status" aria-live="polite">{{ picked.size ? t('heavy.selected', { n: picked.size, mb: savedMb }) : message }}</p>
            <button type="button" class="ccm-btn ccm-btn-primary" :disabled="!sleepKeys.length" data-heavy-sleep @click="doSleep"><Moon :size="14" aria-hidden="true" />{{ t('heavy.sleep') }}</button>
            <button type="button" class="ccm-btn" :disabled="!trimKeys.length" data-heavy-trim @click="doTrim"><Scissors :size="14" aria-hidden="true" />{{ t('heavy.trim', { n: LEAN_SCROLLBACK }) }}</button>
            <button type="button" class="ccm-btn ccm-btn-danger" :disabled="!closeKeys.length" data-heavy-close @click="doClose"><X :size="14" aria-hidden="true" />{{ t('heavy.closePanes') }}</button>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
