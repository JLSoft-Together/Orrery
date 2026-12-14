<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { ChevronRight } from 'lucide-vue-next'
import { retireOverlay } from '../../../core/lib/motion'
import { resumeCommand } from '../lib/crashRecovery'
import { dismissInterrupted, interrupted, interruptedOpen, reopenInterrupted } from '../composables/useInterrupted'
import { useWorkspaceStore } from '../stores/workspace'
import PresetIcon from './PresetIcon.vue'

const { t, locale } = useI18n()
const workspace = useWorkspaceStore()

const panes = computed(() => interrupted.value?.panes ?? [])
const picked = ref<Set<string>>(new Set(panes.value.map((p) => p.key)))
const shown = ref<Set<string>>(new Set())
const busy = ref(false)
const reopenButton = ref<HTMLButtonElement | null>(null)

const savedAt = computed(() => {
  const d = interrupted.value?.at ? new Date(interrupted.value.at) : null
  return d && !Number.isNaN(d.getTime()) ? d.toLocaleString(locale.value, { dateStyle: 'short', timeStyle: 'short' }) : null
})
const allPicked = computed(() => panes.value.every((p) => picked.value.has(p.key)))

function nameOf(cwd: string | undefined): string {
  if (!cwd) return t('interruptedF5.home')
  const parts = cwd.split(/[\\/]/).filter(Boolean)
  return parts[parts.length - 1] ?? cwd
}

function flip(set: Set<string>, key: string): Set<string> {
  const next = new Set(set)
  if (next.has(key)) next.delete(key)
  else next.add(key)
  return next
}

function toggleAll(): void {
  picked.value = allPicked.value ? new Set() : new Set(panes.value.map((p) => p.key))
}

function close(): void {
  interruptedOpen.value = false
}

async function reopen(): Promise<void> {
  if (busy.value || !picked.value.size) return
  busy.value = true
  const ok = await reopenInterrupted(new Set(picked.value), (snap, commands, gone) => workspace.reopenInterrupted(snap, commands, gone))
  busy.value = false
  if (!ok) close()
}

function trap(e: KeyboardEvent): void {
  if (e.key !== 'Tab') return
  const sheet = e.currentTarget as HTMLElement
  const items = [...sheet.querySelectorAll<HTMLElement>('button:not([disabled]), input:not([disabled])')]
  const at = items.indexOf(document.activeElement as HTMLElement)
  const next = items[(at + (e.shiftKey ? -1 : 1) + items.length) % items.length]
  e.preventDefault()
  next?.focus()
}

onMounted(() => reopenButton.value?.focus())
</script>

<template>
  <Teleport to="body">
    <Transition name="ccm-dialog" appear @before-leave="(el) => retireOverlay(el.firstElementChild!)">
      <div class="ccm-scrim fixed inset-0 z-50 flex items-center justify-center p-4" data-interrupted-dialog @click.self="close">
        <div class="ccm-sheet flex max-h-[80dvh] w-full max-w-[560px] flex-col gap-3 p-5" role="dialog" aria-modal="true" aria-labelledby="interrupted-title" @keydown.esc.stop="close" @keydown="trap">
          <div class="flex flex-col gap-1">
            <h2 id="interrupted-title" class="text-base font-semibold text-ink">{{ t('interruptedF5.title') }}</h2>
            <p class="text-xs text-ink-muted">{{ savedAt ? t('interruptedF5.intro', { time: savedAt }) : t('interruptedF5.introNoTime') }}</p>
          </div>
          <ul class="ccm-scroll flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto">
            <li v-for="p in panes" :key="p.key" class="rounded-inner bg-fill" data-interrupted-pane>
              <div class="flex items-center gap-2 px-2 py-1.5">
                <input type="checkbox" class="size-4 shrink-0 cursor-pointer accent-accent" :checked="picked.has(p.key)" :aria-label="t('interruptedF5.pane', { name: nameOf(p.cwd) })" data-interrupted-pick @change="picked = flip(picked, p.key)" />
                <PresetIcon :preset="p.preset" :size="14" class="shrink-0" />
                <div class="min-w-0 flex-1">
                  <p class="truncate text-sm text-ink" :title="p.cwd">{{ nameOf(p.cwd) }}</p>
                  <p class="truncate text-xs text-ink-muted" :class="resumeCommand(p.preset, p.sessionId) ? 'font-mono' : ''">
                    {{ resumeCommand(p.preset, p.sessionId) ? t('interruptedF5.resumes', { cmd: resumeCommand(p.preset, p.sessionId) }) : t('interruptedF5.noSession') }}
                  </p>
                </div>
                <button type="button" class="ccm-btn-plain shrink-0" :aria-expanded="shown.has(p.key)" :title="t('interruptedF5.tail')" :aria-label="t('interruptedF5.tail')" @click="shown = flip(shown, p.key)">
                  <ChevronRight :size="14" class="transition-transform" :class="shown.has(p.key) ? 'rotate-90' : ''" aria-hidden="true" />
                </button>
              </div>
              <pre v-if="shown.has(p.key)" class="ccm-scroll mx-2 mb-2 max-h-40 overflow-auto whitespace-pre-wrap break-all rounded-inner bg-surface p-2 font-mono text-[11px] leading-snug text-ink-muted">{{ p.tail || t('interruptedF5.noTail') }}</pre>
            </li>
          </ul>
          <div class="flex items-center gap-2">
            <button type="button" class="ccm-btn-plain px-2! text-xs" @click="toggleAll">{{ allPicked ? t('interruptedF5.none') : t('interruptedF5.all') }}</button>
            <button type="button" class="ccm-btn-plain ms-auto px-2! text-xs" data-interrupted-skip @click="dismissInterrupted">{{ t('interruptedF5.skip') }}</button>
            <button type="button" class="ccm-btn" @click="close">{{ t('interruptedF5.close') }}</button>
            <button ref="reopenButton" type="button" class="ccm-btn ccm-btn-primary" :disabled="!picked.size || busy" data-interrupted-reopen @click="reopen">
              {{ picked.size ? t('interruptedF5.reopen', { n: picked.size }) : t('interruptedF5.reopenNone') }}
            </button>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
