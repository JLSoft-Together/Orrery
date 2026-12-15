<script setup lang="ts">
import { defineAsyncComponent, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { Rocket, X } from 'lucide-vue-next'
import { retireOverlay } from '../../../core/lib/motion'
import { desktop } from '../../../core/lib/desktop'
import { hasQa } from '../lib/qaChecklist'
import QaChecklistPanel from './QaChecklistPanel.vue'
import ReleaseBuildPanel from './ReleaseBuildPanel.vue'
import ReleaseSendPanel from './ReleaseSendPanel.vue'
import ReleaseBoardPanel from './ReleaseBoardPanel.vue'
import { hasBoard } from '../lib/releaseBoard'
import { useUiStore } from '../../../core/stores/ui'

const QaScenarioPanel = defineAsyncComponent(() => import('@features/qalab').then((m) => m.QaScenarioPanel))
const QaCasePanel = defineAsyncComponent(() => import('@features/qalab').then((m) => m.QaCasePanel))
const hasLab = typeof (desktop as unknown as Record<string, unknown> | undefined)?.qaScnList === 'function'

type Tab = 'board' | 'build' | 'send' | 'qa' | 'scenarios' | 'case'
const props = defineProps<{ open: boolean; root: string }>()
const emit = defineEmits<{ close: [] }>()
const { t } = useI18n()
const ui = useUiStore()
const tab = ref<Tab>(hasBoard ? 'board' : 'build')
const sendPath = ref<string | null>(null)
const sheet = ref<HTMLElement | null>(null)
let restoreFocus: HTMLElement | null = null
const tabs: Tab[] = [...(hasBoard ? (['board'] as Tab[]) : []), ...(['build', 'send'] as Tab[]), ...(hasQa ? (['qa'] as Tab[]) : []), ...(hasLab ? (['scenarios', 'case'] as Tab[]) : [])]
const tabLabel = (k: Tab): string => (k === 'scenarios' || k === 'case' ? t(`qaLab.tab.${k}`) : t(`releaseTools.tab.${k}`))

watch(
  () => props.open,
  async (open) => {
    if (!open) return
    restoreFocus = document.activeElement as HTMLElement | null
    await nextTick()
    sheet.value?.querySelector<HTMLElement>('[data-release-close]')?.focus()
  },
  { immediate: true },
)

function close(): void {
  emit('close')
  if (restoreFocus?.isConnected) restoreFocus.focus()
  restoreFocus = null
}

function toSend(path: string): void {
  sendPath.value = path
  tab.value = 'send'
}

function openCheck(): void {
  close()
  ui.releaseCheck = { dir: props.root }
}

function trap(e: KeyboardEvent): void {
  if (e.key === 'Escape') {
    e.preventDefault()
    e.stopPropagation()
    close()
    return
  }
  if (e.key !== 'Tab' || !sheet.value) return
  const f = [...sheet.value.querySelectorAll<HTMLElement>('button:not([disabled]), input, textarea, [role="tab"]')]
  if (e.shiftKey && document.activeElement === f[0]) {
    e.preventDefault()
    f.at(-1)?.focus()
  } else if (!e.shiftKey && document.activeElement === f.at(-1)) {
    e.preventDefault()
    f[0]?.focus()
  }
}
</script>

<template>
  <Teleport to="body">
    <Transition name="ccm-dialog" @before-leave="(el) => retireOverlay(el.firstElementChild!)">
      <div v-if="open" class="ccm-scrim fixed inset-0 z-50 flex items-start justify-center px-3 pt-[6vh] sm:px-4" @mousedown.self="close">
        <div ref="sheet" role="dialog" aria-modal="true" aria-labelledby="release-tools-title" class="ccm-sheet flex max-h-[86vh] w-full max-w-[760px] flex-col overflow-hidden" data-release-tools @keydown="trap">
          <header class="flex items-center gap-2 border-b border-line px-4 py-3">
            <Rocket :size="16" class="shrink-0 text-ink-muted" aria-hidden="true" />
            <h2 id="release-tools-title" class="mr-auto min-w-0 truncate text-sm font-semibold text-ink">{{ t('releaseTools.title') }}</h2>
            <button type="button" class="ccm-btn-plain shrink-0" :title="t('releaseTools.close')" :aria-label="t('releaseTools.close')" data-release-close @click="close"><X :size="14" aria-hidden="true" /></button>
          </header>
          <div class="flex gap-1 border-b border-line px-3 pt-1.5" role="tablist">
            <button v-for="k in tabs" :key="k" type="button" role="tab" :aria-selected="tab === k" class="rounded-t-inner px-3 py-1.5 text-xs font-medium" :class="tab === k ? 'bg-fill text-ink' : 'text-ink-muted'" :data-release-tab="k" @click="tab = k">
              {{ tabLabel(k) }}
            </button>
          </div>
          <div class="ccm-scroll @container min-h-0 flex-1 overflow-x-hidden overflow-y-auto p-4" role="tabpanel">
            <ReleaseBoardPanel v-if="tab === 'board'" :root="root" @check="openCheck" @tab="(k) => (tab = k)" />
            <ReleaseBuildPanel v-else-if="tab === 'build'" :root="root" @send="toSend" />
            <ReleaseSendPanel v-else-if="tab === 'send'" :root="root" :path="sendPath" />
            <QaChecklistPanel v-else-if="tab === 'qa'" :root="root" />
            <QaScenarioPanel v-else-if="tab === 'scenarios'" :root="root" />
            <QaCasePanel v-else :root="root" />
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
