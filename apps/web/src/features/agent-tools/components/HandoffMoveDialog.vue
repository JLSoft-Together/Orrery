<script setup lang="ts">
import { computed, nextTick, onMounted, ref, shallowRef, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { cleanPanePrompt } from '@ccm/shared'
import { ArrowRightLeft, FileText, X } from 'lucide-vue-next'
import { now, relativeTime } from '../../../core/lib/format'
import { baseName } from '../../../core/lib/preview'
import { useToastsStore } from '../../../core/stores/toasts'
import { useUiStore } from '../../../core/stores/ui'
import { useWorkspaceStore } from '../../workspace/stores/workspace'
import { hasHandoff, loadHandoffPreview, loadHandoffs } from '../lib/handoffBridge'
import { handoffPrompt, PREVIEW_LINES, type HandoffEntry } from '../lib/handoffMove'
import { useHandoffMoveStore } from '../stores/handoffMove'

const { t, locale } = useI18n()
const host = useHandoffMoveStore()
const workspace = useWorkspaceStore()
const toasts = useToastsStore()
const ui = useUiStore()

const list = shallowRef<HandoffEntry[]>([])
const loading = ref(true)
const selected = ref<string | null>(null)
const lines = shallowRef<string[] | null>(null)
const previewState = ref<'idle' | 'loading' | 'fail'>('idle')
const card = ref<HTMLElement | null>(null)
let seq = 0

const dir = computed(() => host.request?.dir ?? '')
const prompt = computed(() => (selected.value ? handoffPrompt(selected.value) : ''))
const ago = (at: number): string => relativeTime(at, locale.value, now.value) ?? ''

async function pick(name: string): Promise<void> {
  const mine = ++seq
  selected.value = name
  lines.value = null
  previewState.value = 'loading'
  const got = await loadHandoffPreview(dir.value, name)
  if (mine !== seq) return
  lines.value = got
  previewState.value = got ? 'idle' : 'fail'
}

async function load(): Promise<void> {
  loading.value = true
  list.value = hasHandoff() ? await loadHandoffs(dir.value) : []
  loading.value = false
  const first = list.value[0]
  if (first) await pick(first.name)
}

onMounted(async () => {
  await load()
  await nextTick()
  card.value?.focus()
})

watch(dir, () => void load())

function close(): void {
  host.close()
}

function openPane(): void {
  const name = selected.value
  const text = name ? cleanPanePrompt(handoffPrompt(name)) : undefined
  if (!name || !text) return
  const pane = workspace.launch('claude', dir.value)
  if (!pane) {
    toasts.push({ id: 'handoff-move-failed', kind: 'warning', text: t('handoffMoveV122.openFailed'), timeoutMs: 6000 })
    return
  }
  pane.prefill = text
  const from = host.request?.terminalId ? workspace.paneByTerminal.get(host.request.terminalId) : undefined
  if (from && from.key !== pane.key) from.handedOffAt = Date.now()
  if (ui.view !== 'workspace') ui.setView('workspace')
  toasts.push({ id: 'handoff-move-opened', kind: 'info', text: t('handoffMoveV122.opened'), timeoutMs: 6000 })
  close()
}

function onKey(e: KeyboardEvent): void {
  if (e.key === 'Escape' && !e.defaultPrevented) {
    e.preventDefault()
    e.stopPropagation()
    close()
  }
}
</script>

<template>
  <Teleport to="body">
    <div class="fixed inset-0 z-50 grid place-items-center ccm-scrim p-4" data-handoff-layer @pointerdown.self="close" @keydown="onKey">
      <div
        ref="card"
        tabindex="-1"
        class="ccm-sheet flex max-h-[min(84vh,640px)] w-[min(94vw,560px)] flex-col overflow-hidden outline-none"
        role="dialog"
        aria-modal="true"
        :aria-label="t('handoffMoveV122.title')"
        data-handoff-move
      >
        <header class="flex h-11 shrink-0 items-center gap-2 border-b border-line pr-1.5 pl-3">
          <ArrowRightLeft :size="14" class="shrink-0 text-ink-muted" aria-hidden="true" />
          <h2 class="min-w-0 flex-1 truncate text-sm font-semibold text-ink" :title="dir">{{ t('handoffMoveV122.title') }}: {{ baseName(dir) }}</h2>
          <button type="button" class="ccm-btn-plain shrink-0" :title="t('handoffMoveV122.close')" :aria-label="t('handoffMoveV122.close')" @click="close">
            <X :size="14" aria-hidden="true" />
          </button>
        </header>

        <div class="min-h-0 flex-1 overflow-y-auto px-3 py-2 text-xs">
          <p v-if="!hasHandoff()" class="text-ink-muted" role="status">{{ t('handoffMoveV122.unavailable') }}</p>
          <p v-else-if="loading" class="text-ink-muted" role="status">{{ t('handoffMoveV122.loading') }}</p>
          <p v-else-if="!list.length" class="text-ink-muted" role="status" data-handoff-empty>{{ t('handoffMoveV122.none') }}</p>
          <template v-else>
            <h3 class="mb-1 text-2xs font-semibold text-ink-muted">{{ t('handoffMoveV122.list') }}</h3>
            <ul class="mb-3 flex flex-col gap-0.5" role="listbox" :aria-label="t('handoffMoveV122.list')">
              <li v-for="h in list" :key="h.name" role="presentation">
                <button
                  type="button"
                  role="option"
                  :aria-selected="selected === h.name"
                  class="flex w-full min-w-0 cursor-pointer items-center gap-2 rounded-inner px-2 py-1.5 text-left hover:bg-fill"
                  :class="selected === h.name ? 'bg-fill-strong text-ink' : 'text-ink-muted'"
                  :data-handoff-row="h.name"
                  @click="pick(h.name)"
                >
                  <FileText :size="13" class="shrink-0" aria-hidden="true" />
                  <span class="min-w-0 flex-1 truncate font-mono text-2xs" :title="h.name">{{ h.name }}</span>
                  <span class="shrink-0 text-2xs tabular-nums">{{ t('handoffMoveV122.edited', { ago: ago(h.modifiedAt) }) }}</span>
                </button>
              </li>
            </ul>
            <h3 class="mb-1 text-2xs font-semibold text-ink-muted">{{ t('handoffMoveV122.preview', { n: PREVIEW_LINES }) }}</h3>
            <p v-if="previewState === 'loading'" class="text-ink-muted" role="status">{{ t('handoffMoveV122.previewLoading') }}</p>
            <p v-else-if="previewState === 'fail'" class="text-warning" role="status" data-handoff-preview-fail>{{ t('handoffMoveV122.previewFail') }}</p>
            <pre v-else-if="lines" class="max-h-56 overflow-auto rounded-inner border border-line bg-fill p-2 font-mono text-2xs whitespace-pre-wrap text-ink" data-handoff-preview>{{ lines.join('\n') }}</pre>
            <p class="mt-3 text-2xs text-ink-muted">{{ t('handoffMoveV122.willFill') }}</p>
            <p v-if="prompt" class="mt-1 rounded-inner border border-line px-2 py-1 font-mono text-2xs text-ink" data-handoff-line>{{ prompt }}</p>
          </template>
        </div>

        <footer class="flex shrink-0 items-center justify-end gap-2 border-t border-line px-3 py-2">
          <button type="button" class="ccm-btn" @click="close">{{ t('handoffMoveV122.close') }}</button>
          <button type="button" class="ccm-btn ccm-btn-primary" :disabled="!selected || loading" data-handoff-open @click="openPane">
            <ArrowRightLeft :size="13" aria-hidden="true" />{{ t('handoffMoveV122.open') }}
          </button>
        </footer>
      </div>
    </div>
  </Teleport>
</template>
