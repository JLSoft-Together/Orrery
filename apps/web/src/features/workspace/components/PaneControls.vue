<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import { Columns2, Mail, Maximize2, Minimize2, X } from 'lucide-vue-next'
import type { PtyPreset } from '@ccm/shared'
import { retireOverlay } from '../../../core/lib/motion'
import type { SplitChoice } from '../stores/workspace'
import SplitMenu from './SplitMenu.vue'

const props = withDefaults(
  defineProps<{
    zoomable: boolean
    zoomed: boolean
    hiddenCount: number
    hiddenLabel: string
    hiddenNews?: boolean
    hiddenClass?: string
    zoomLabel: string
    splitShown?: boolean
    splitLabel: string
    closeLabel: string
    current: PtyPreset | null
    reveal?: string
    tour?: boolean
    fallback?: HTMLElement | null
  }>(),
  { hiddenNews: false, hiddenClass: '', splitShown: true, reveal: '', tour: false, fallback: null },
)
const emit = defineEmits<{ split: [choice: SplitChoice]; close: []; zoom: [] }>()

const anchor = ref<DOMRect | null>(null)
const button = ref<HTMLButtonElement | null>(null)

function toggleSplit(from?: HTMLElement): void {
  if (anchor.value) {
    anchor.value = null
    return
  }
  anchor.value = (button.value ?? from ?? props.fallback)?.getBoundingClientRect() ?? null
}

function closeSplit(): void {
  anchor.value = null
}

window.addEventListener('resize', closeSplit)
onBeforeUnmount(() => window.removeEventListener('resize', closeSplit))

defineExpose({ toggleSplit, closeSplit })
</script>

<template>
  <Transition name="ccm-fade">
    <button
      v-if="zoomed && hiddenCount > 0"
      type="button"
      class="inline-flex h-5 shrink-0 cursor-pointer items-center rounded-inner bg-accent-soft px-1.5 text-2xs font-medium text-accent-ink tabular-nums transition-colors duration-(--ccm-dur-fast) ease-out-quint hover:text-ink @max-[300px]:hidden"
      :class="hiddenClass"
      :title="hiddenLabel"
      :aria-label="hiddenLabel"
      data-pane-hidden
      @click="emit('zoom')"
    >
      <Transition name="ccm-fade">
        <Mail v-if="hiddenNews" :size="10" class="mr-1 shrink-0 text-peer" aria-hidden="true" data-pane-hidden-peer />
      </Transition>
      +{{ hiddenCount }}
    </button>
  </Transition>
  <button
    v-if="zoomable || zoomed"
    type="button"
    class="ccm-btn-plain shrink-0 @max-[300px]:min-w-6 @max-[300px]:px-1"
    :class="zoomed ? '' : reveal"
    :aria-pressed="zoomed"
    :title="zoomLabel"
    :aria-label="zoomLabel"
    data-pane-zoom
    @click="emit('zoom')"
  >
    <span class="grid *:[grid-area:1/1]">
      <Transition name="ccm-fade">
        <Minimize2 v-if="zoomed" :size="14" aria-hidden="true" />
        <Maximize2 v-else :size="14" aria-hidden="true" />
      </Transition>
    </span>
  </button>
  <button
    v-if="splitShown"
    ref="button"
    type="button"
    class="ccm-btn-plain shrink-0 aria-expanded:bg-fill @max-[300px]:min-w-6 @max-[300px]:px-1"
    :class="reveal ? `${reveal} aria-expanded:opacity-100` : ''"
    :title="splitLabel"
    :aria-label="splitLabel"
    aria-haspopup="menu"
    data-pane-split
    :aria-expanded="!!anchor"
    :data-tour="tour ? 'ws-split' : undefined"
    @click="toggleSplit()"
  >
    <Columns2 :size="14" aria-hidden="true" />
  </button>
  <Teleport to="body">
    <Transition name="ccm-menu" @before-leave="retireOverlay">
      <SplitMenu v-if="anchor" :anchor="anchor" :current="current" :trigger="button ?? fallback" @pick="(c) => emit('split', c)" @close="anchor = null" />
    </Transition>
  </Teleport>
  <button
    type="button"
    class="ccm-btn-plain shrink-0 @max-[300px]:min-w-6 @max-[300px]:px-1"
    :title="closeLabel"
    :aria-label="closeLabel"
    data-pane-close
    @click="emit('close')"
  >
    <X :size="14" aria-hidden="true" />
  </button>
</template>
