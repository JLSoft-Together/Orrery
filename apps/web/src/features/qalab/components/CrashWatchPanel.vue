<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Bug, ChevronDown, ChevronRight, CircleAlert, Eye, EyeOff, Send, Trash2 } from 'lucide-vue-next'
import type { AdbDevice, QaWatchSig, QaWatchState } from '@ccm/shared'
import { crashBlocks, crashPrompt, useRunStore } from '@features/run'
import { fileMention } from '@features/agent-tools'
import { desktop } from '../../../core/lib/desktop'
import { qa, sigLines, sigRoot } from '../lib/qaLab'

const props = defineProps<{ devices: AdbDevice[] }>()
const { t } = useI18n()
const run = useRunStore()
const state = ref<QaWatchState | null>(null)
const open = ref<string | null>(null)
const error = ref<string | null>(null)
const note = ref<string | null>(null)
const busy = ref<string | null>(null)

const ready = computed(() => props.devices.filter((x) => x.online && x.state === 'ready'))
const watching = (id: string): boolean => !!state.value?.live.some((l) => l.device === id)

async function load(): Promise<void> {
  state.value = await qa.watchState()
}
onMounted(load)
const off = qa.onEvent((e) => {
  if (e.kind === 'watch') state.value = e.state
})
onBeforeUnmount(off)

async function toggle(dev: AdbDevice): Promise<void> {
  error.value = null
  busy.value = dev.id
  try {
    const r = await qa.watchSet(dev.id, !watching(dev.id), dev.name)
    if (r.ok) state.value = r
    else error.value = r.error
  } finally {
    busy.value = null
  }
}

async function clear(key: string | null): Promise<void> {
  const r = await qa.watchClear(key)
  if (r) state.value = r
}

function sendAgent(sig: QaWatchSig): void {
  error.value = null
  note.value = null
  const root = sigRoot(sig, Object.values(run.sessions))
  if (!root) {
    error.value = 'noAgent'
    return
  }
  const win = desktop?.platform === 'win32'
  const block = crashBlocks(sigLines(sig))[0]
  const fallback = [`App crash on ${sig.devices.join(', ')} x${sig.count}:`, ...sig.top].join('\n')
  const ok = run.fillAgent(root, (cwd) => (block ? crashPrompt({ key: block.key, block, count: sig.count, firstAt: sig.first }, [], (p) => fileMention(p, cwd, win)) : fallback))
  if (ok) note.value = t('qaLab.filled')
  else error.value = 'noAgent'
}
</script>

<template>
  <section class="mt-6 flex flex-col gap-3" :aria-label="t('qaLab.watch.title')" data-qa-watch>
    <div class="flex flex-wrap items-end gap-x-4 gap-y-1">
      <h3 class="text-base font-semibold">{{ t('qaLab.watch.title') }}</h3>
      <p class="min-w-0 flex-1 text-xs text-ink-muted">{{ t('qaLab.watch.subtitle') }}</p>
    </div>
    <p v-if="!ready.length" class="text-xs text-ink-muted">{{ t('qaLab.watch.noDevice') }}</p>
    <ul v-else class="flex flex-wrap gap-2">
      <li v-for="dev in ready" :key="dev.id">
        <button
          type="button"
          role="switch"
          class="ccm-btn"
          :aria-checked="watching(dev.id)"
          :disabled="busy === dev.id"
          :data-qa-watch-toggle="dev.id"
          :data-on="watching(dev.id) || undefined"
          @click="toggle(dev)"
        >
          <component :is="watching(dev.id) ? Eye : EyeOff" :size="13" :class="watching(dev.id) ? 'text-st-done' : 'text-ink-faint'" aria-hidden="true" />
          <span class="max-w-40 truncate">{{ dev.name }}</span>
          <span :class="watching(dev.id) ? 'text-st-done' : 'text-ink-muted'">{{ t(watching(dev.id) ? 'qaLab.watch.on' : 'qaLab.watch.off') }}</span>
        </button>
      </li>
    </ul>
    <div v-if="state?.sigs.length" class="flex flex-col gap-1">
      <div class="flex items-center gap-2">
        <span class="inline-flex items-center gap-1 text-xs font-medium text-st-error"><Bug :size="13" aria-hidden="true" />{{ t('qaLab.watch.count', { n: state.sigs.length }) }}</span>
        <button type="button" class="ccm-btn-plain ml-auto text-xs" data-qa-watch-clear-all @click="clear(null)"><Trash2 :size="13" aria-hidden="true" />{{ t('qaLab.watch.clearAll') }}</button>
      </div>
      <ul class="ccm-group divide-y divide-line overflow-hidden text-xs">
        <li v-for="s in state.sigs" :key="s.key" class="flex min-w-0 flex-col gap-1 px-3 py-2" :data-qa-watch-sig="s.kind">
          <div class="flex min-w-0 flex-wrap items-center gap-2">
            <button type="button" class="flex min-w-0 flex-1 items-center gap-1.5 text-left" :aria-expanded="open === s.key" @click="open = open === s.key ? null : s.key">
              <component :is="open === s.key ? ChevronDown : ChevronRight" :size="13" class="shrink-0 text-ink-faint" aria-hidden="true" />
              <CircleAlert :size="13" class="shrink-0 text-st-error" aria-hidden="true" />
              <span class="min-w-0 truncate font-medium text-ink">{{ s.top[0] ?? s.exception }}</span>
            </button>
            <span class="font-medium text-st-error">{{ t('qaLab.watch.times', { n: s.count }) }}</span>
            <span class="max-w-48 truncate text-ink-muted">{{ s.package ?? '' }} {{ s.devices.join(', ') }}</span>
            <span class="text-ink-faint">{{ new Date(s.last).toLocaleString() }}</span>
          </div>
          <template v-if="open === s.key">
            <pre class="ccm-scroll max-h-56 overflow-auto rounded-inner bg-fill p-2 font-mono text-2xs whitespace-pre-wrap break-all text-ink-muted" data-qa-watch-log>{{ s.lines.join('\n') }}</pre>
            <div class="flex flex-wrap gap-2">
              <button type="button" class="ccm-btn" data-qa-watch-agent @click="sendAgent(s)"><Send :size="13" aria-hidden="true" />{{ t('qaLab.sendAgent') }}</button>
              <button type="button" class="ccm-btn-plain" @click="clear(s.key)"><Trash2 :size="13" aria-hidden="true" />{{ t('qaLab.watch.clear') }}</button>
            </div>
          </template>
        </li>
      </ul>
    </div>
    <p v-if="error" class="text-xs text-st-error" role="alert">{{ error === 'noAgent' ? t('qaLab.noAgent') : t('qaLab.error', { code: error }) }}</p>
    <p v-if="note" class="text-xs text-st-done" role="status">{{ note }}</p>
  </section>
</template>
