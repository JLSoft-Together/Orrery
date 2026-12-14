<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Briefcase } from 'lucide-vue-next'
import { menuPosition } from '../../../core/lib/menu'
import { shareOn, shownName } from '../../../core/lib/shareMode'
import { JOB_MAX, matchSuggestions, parseJob } from '../lib/jobLabel'

const props = defineProps<{ at: DOMRect; value: string; suggestions: string[] }>()
const emit = defineEmits<{ save: [raw: string]; clear: []; close: [] }>()

const { t } = useI18n()
const WIDTH = 288
const root = ref<HTMLElement | null>(null)
const field = ref<HTMLInputElement | null>(null)
const height = ref(0)
const text = ref(shareOn.value ? '' : props.value)

const style = computed(() => {
  const p = menuPosition(props.at, WIDTH, height.value, window.innerWidth, window.innerHeight)
  return { left: `${p.left}px`, top: `${p.top}px`, width: `${WIDTH}px`, '--ccm-origin': p.origin, visibility: height.value ? ('visible' as const) : ('hidden' as const) }
})
const parsed = computed(() => parseJob(text.value))
const normalized = computed(() => (parsed.value && parsed.value !== text.value.trim() ? parsed.value : ''))
const shownSuggestions = computed(() => matchSuggestions(props.suggestions, text.value).slice(0, 6))

function submit(raw = text.value): void {
  if (parseJob(raw)) emit('save', raw)
  else if (props.value) emit('clear')
  else emit('close')
}

function onOutside(e: PointerEvent): void {
  if (!root.value?.contains(e.target as Node)) emit('close')
}

onMounted(async () => {
  await nextTick()
  height.value = root.value?.offsetHeight ?? 0
  field.value?.focus()
  field.value?.select()
  document.addEventListener('pointerdown', onOutside, true)
})
onBeforeUnmount(() => document.removeEventListener('pointerdown', onOutside, true))
</script>

<template>
  <div
    ref="root"
    class="ccm-menu fixed z-50 flex flex-col gap-2 p-2 outline-none ccm-focus"
    :style="style"
    role="dialog"
    :aria-label="t('jobF6.title')"
    data-job-popover
    @keydown.esc.stop="emit('close')"
  >
    <div class="flex items-center gap-2 px-1 pt-0.5">
      <Briefcase :size="14" class="shrink-0 text-ink-muted" aria-hidden="true" />
      <span class="truncate text-sm font-semibold text-ink">{{ t('jobF6.title') }}</span>
    </div>
    <input
      ref="field"
      v-model="text"
      class="ccm-field h-8 min-w-0 text-sm"
      :maxlength="JOB_MAX * 4"
      :placeholder="t('jobF6.placeholder')"
      :aria-label="t('jobF6.title')"
      spellcheck="false"
      autocomplete="off"
      data-job-input
      @keydown.enter.prevent="submit()"
    />
    <p v-if="normalized" class="truncate px-1 text-2xs text-ink-muted" data-job-normalized>{{ t('jobF6.normalized', { label: normalized }) }}</p>
    <ul v-if="shownSuggestions.length" class="flex flex-wrap gap-1" :aria-label="t('jobF6.used')">
      <li v-for="s in shownSuggestions" :key="s" class="min-w-0">
        <button type="button" class="ccm-btn h-6 max-w-full px-2 text-2xs" data-job-suggestion @click="submit(s)">
          <span class="min-w-0 truncate">{{ shownName(s) }}</span>
        </button>
      </li>
    </ul>
    <div class="flex items-center justify-end gap-1.5">
      <button v-if="value" type="button" class="ccm-btn-plain h-7 px-2 text-xs" data-job-clear @click="emit('clear')">{{ t('jobF6.menu.clear') }}</button>
      <button type="button" class="ccm-btn h-7 px-3 text-xs" @click="emit('close')">{{ t('jobF6.cancel') }}</button>
      <button type="button" class="ccm-btn h-7 px-3 text-xs font-semibold text-accent-ink" :disabled="!parsed" data-job-save @click="submit()">{{ t('jobF6.save') }}</button>
    </div>
  </div>
</template>
