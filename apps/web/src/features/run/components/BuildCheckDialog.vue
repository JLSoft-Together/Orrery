<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleCheck, CircleHelp, CircleX, FileSearch, LoaderCircle, PackageSearch, RefreshCw, SkipForward, TriangleAlert, X } from 'lucide-vue-next'
import type { BuildStatus } from '@ccm/shared'
import { retireOverlay } from '../../../core/lib/motion'
import { buildPick, buildUi, checking, results, runBuildCheck, skipBuildCheck, statusTone } from '../lib/buildCheck'
import BuildCompare from './BuildCompare.vue'

const { t, te } = useI18n()
const tab = ref<'result' | 'history'>('result')
const sheet = ref<HTMLElement | null>(null)
let restoreFocus: HTMLElement | null = null
const ICON = { ok: CircleCheck, warn: TriangleAlert, fail: CircleX, unknown: CircleHelp }

const path = computed(() => buildUi.path)
const result = computed(() => (path.value ? results.value[path.value] : undefined))
const busy = computed(() => !!path.value && !!checking.value[path.value])
const entry = computed(() => (result.value?.ok ? result.value.entry : null))
const blocked = computed(() => !!result.value?.ok && result.value.blocked)
const skipped = computed(() => !!result.value?.ok && result.value.skipped)
const error = computed(() => (result.value && !result.value.ok ? result.value.error : null))

function reasonText(c: { id: string; reason: string; params: Record<string, unknown> }): string {
  const key = `buildCheck.reason.${c.id}.${c.reason}`
  const p = c.params
  return te(key) ? t(key, { ...p, ids: Array.isArray(p.ids) ? p.ids.join(', ') : '' }) : c.reason
}

watch(
  () => [buildUi.open, buildUi.path] as const,
  async ([open, p]) => {
    if (!open) return
    restoreFocus ??= document.activeElement as HTMLElement | null
    tab.value = 'result'
    if (p) void runBuildCheck(buildUi.root, p)
    await nextTick()
    sheet.value?.querySelector<HTMLElement>('[data-build-check-close]')?.focus()
  },
  { immediate: true },
)

function close(): void {
  buildUi.open = false
  if (restoreFocus?.isConnected) restoreFocus.focus()
  restoreFocus = null
}

async function pick(): Promise<void> {
  const file = await buildPick(buildUi.root)
  if (!file) return
  buildUi.path = file
  tab.value = 'result'
  void runBuildCheck(buildUi.root, file, true)
}

const recheck = (): void => void (path.value && runBuildCheck(buildUi.root, path.value, true))

function trap(e: KeyboardEvent): void {
  if (e.key === 'Escape') {
    e.preventDefault()
    e.stopPropagation()
    close()
    return
  }
  if (e.key !== 'Tab' || !sheet.value) return
  const f = [...sheet.value.querySelectorAll<HTMLElement>('button:not([disabled]), [role="tab"]')]
  if (e.shiftKey && document.activeElement === f[0]) {
    e.preventDefault()
    f.at(-1)?.focus()
  } else if (!e.shiftKey && document.activeElement === f.at(-1)) {
    e.preventDefault()
    f[0]?.focus()
  }
}

const statusOf = (s: string): BuildStatus => (s === 'ok' || s === 'warn' || s === 'fail' ? s : 'unknown')
</script>

<template>
  <Teleport to="body">
    <Transition name="ccm-dialog" @before-leave="(el) => retireOverlay(el.firstElementChild!)">
      <div v-if="buildUi.open" class="ccm-scrim fixed inset-0 z-50 flex items-start justify-center px-3 pt-[6vh] sm:px-4" @mousedown.self="close">
        <div ref="sheet" role="dialog" aria-modal="true" aria-labelledby="build-check-title" class="ccm-sheet flex max-h-[86vh] w-full max-w-[820px] flex-col overflow-hidden" data-build-check @keydown="trap">
          <header class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-3">
            <PackageSearch :size="16" class="shrink-0 text-ink-muted" aria-hidden="true" />
            <h2 id="build-check-title" class="mr-auto min-w-0 truncate text-sm font-semibold text-ink">{{ t('buildCheck.title') }}</h2>
            <button type="button" class="ccm-btn" data-build-check-pick @click="pick"><FileSearch :size="13" aria-hidden="true" />{{ t('buildCheck.pick') }}</button>
            <button type="button" class="ccm-btn-plain shrink-0" :title="t('buildCheck.close')" :aria-label="t('buildCheck.close')" data-build-check-close @click="close"><X :size="14" aria-hidden="true" /></button>
          </header>
          <div class="flex gap-1 border-b border-line px-3 pt-1.5" role="tablist">
            <button v-for="k in (['result', 'history'] as const)" :key="k" type="button" role="tab" :aria-selected="tab === k" class="rounded-t-inner px-3 py-1.5 text-xs font-medium" :class="tab === k ? 'bg-fill text-ink' : 'text-ink-muted'" :data-build-tab="k" @click="tab = k">
              {{ t(k === 'result' ? 'buildCheck.tabResult' : 'buildCheck.tabHistory') }}
            </button>
          </div>

          <div v-if="tab === 'result'" class="ccm-scroll flex min-h-0 flex-1 flex-col gap-3 overflow-x-hidden overflow-y-auto p-4">
            <p v-if="busy" class="flex items-center gap-2 text-xs text-ink-muted" role="status"><LoaderCircle :size="13" class="ccm-spin" aria-hidden="true" />{{ t('buildCheck.checking') }}</p>
            <p v-else-if="error" class="flex items-start gap-1.5 text-xs text-st-error" role="alert" data-build-check-error><CircleX :size="14" class="mt-px shrink-0" aria-hidden="true" />{{ t(`buildCheck.error.${error}`) }}</p>
            <p v-else-if="!entry" class="text-xs text-ink-muted" data-build-check-empty>{{ t('buildCheck.empty') }}</p>
            <template v-if="entry && !busy">
              <div class="flex min-w-0 flex-col gap-0.5 text-xs" data-build-check-file>
                <p class="text-2xs font-semibold text-ink-faint">{{ t('buildCheck.file') }}</p>
                <p class="break-all font-mono text-ink" :title="entry.path">{{ entry.path }}</p>
                <p class="text-2xs text-ink-faint">{{ t('buildCheck.machine') }}: {{ entry.machine }}</p>
              </div>
              <p class="flex items-center gap-1.5 text-sm font-semibold" :class="statusTone(entry.status)" data-build-check-overall :data-status="entry.status">
                <component :is="ICON[statusOf(entry.status)]" :size="15" aria-hidden="true" />{{ t(`buildCheck.status.${entry.status}`) }}
              </p>
              <table class="w-full table-fixed text-left text-xs" data-build-check-table>
                <thead>
                  <tr class="text-2xs text-ink-faint">
                    <th class="w-[22%] py-1 pr-2 font-semibold">{{ t('buildCheck.colCheck') }}</th>
                    <th class="w-[17%] py-1 pr-2 font-semibold">{{ t('buildCheck.colStatus') }}</th>
                    <th class="py-1 pr-2 font-semibold">{{ t('buildCheck.colReason') }}</th>
                    <th class="w-[18%] py-1 font-semibold">{{ t('buildCheck.colSource') }}</th>
                  </tr>
                </thead>
                <tbody class="divide-y divide-line">
                  <tr v-for="c in entry.checks" :key="c.id" class="align-top" :data-build-row="c.id" :data-status="c.status">
                    <td class="py-1.5 pr-2 font-medium text-ink">{{ t(`buildCheck.check.${c.id}`) }}</td>
                    <td class="py-1.5 pr-2">
                      <span class="inline-flex items-center gap-1 font-medium" :class="statusTone(c.status)"><component :is="ICON[statusOf(c.status)]" :size="13" aria-hidden="true" />{{ t(`buildCheck.status.${c.status}`) }}</span>
                    </td>
                    <td class="min-w-0 py-1.5 pr-2 break-words text-ink-muted">{{ reasonText(c) }}</td>
                    <td class="py-1.5 text-ink-muted">{{ t(`buildCheck.source.${c.source}`) }}</td>
                  </tr>
                </tbody>
              </table>
              <p v-if="blocked" class="text-2xs text-st-error" data-build-check-blocked-note>{{ t('buildCheck.blockedNote') }}</p>
              <p v-else-if="skipped" class="text-2xs text-ink-faint">{{ t('buildCheck.skipped') }}</p>
              <div class="flex flex-wrap gap-2">
                <button type="button" class="ccm-btn" data-build-check-recheck @click="recheck"><RefreshCw :size="13" aria-hidden="true" />{{ t('buildCheck.recheck') }}</button>
                <button v-if="blocked" type="button" class="ccm-btn" :title="t('buildCheck.skipTitle')" data-build-check-dialog-skip @click="skipBuildCheck(buildUi.root, path!)"><SkipForward :size="13" aria-hidden="true" />{{ t('buildCheck.skip') }}</button>
              </div>
            </template>
          </div>
          <BuildCompare v-else :root="buildUi.root" />
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
