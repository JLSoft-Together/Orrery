<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { GripVertical } from 'lucide-vue-next'
import { isMac } from '../../../core/lib/platform'
import { isHeadBlank, zoomKeys } from '../lib/paneHead'
import type { SplitChoice } from '../stores/workspace'
import PaneControls from './PaneControls.vue'

/** Split + close for browser / file / changes panes, slotted into their own toolbars; `movable` adds the drag grip. */
const props = defineProps<{ movable?: boolean; zoomable: boolean; zoomed: boolean; hiddenCount: number }>()
const emit = defineEmits<{ split: [choice: SplitChoice]; close: []; zoom: [] }>()

const { t } = useI18n()
const root = ref<HTMLElement | null>(null)

const zoomLabel = computed(() => t(props.zoomed ? 'workspace.paneHead.unzoom' : 'workspace.paneHead.zoom', { key: zoomKeys(isMac) }))
const hiddenLabel = computed(() => t('workspace.paneHead.hidden', { n: props.hiddenCount }, props.hiddenCount))

let bar: HTMLElement | null = null
function onBarDblClick(e: MouseEvent): void {
  if (!bar || !(props.zoomable || props.zoomed) || !isHeadBlank(e.target, bar)) return
  e.preventDefault()
  emit('zoom')
}

onMounted(() => {
  bar = root.value?.closest<HTMLElement>('[data-pane-head]') ?? root.value?.parentElement ?? null
  bar?.addEventListener('dblclick', onBarDblClick)
})

onBeforeUnmount(() => {
  bar?.removeEventListener('dblclick', onBarDblClick)
})
</script>

<template>
  <span ref="root" class="flex shrink-0 items-center gap-0.5 border-l border-line pl-1">
    <span
      v-if="movable"
      class="inline-flex size-7 shrink-0 cursor-grab items-center justify-center rounded-[5px] text-ink-faint hover:bg-fill hover:text-ink @max-[300px]:w-6"
      :title="t('workspace.drag.paneHint', { key: isMac ? '⌘' : 'Ctrl' })"
      data-pane-grip
    >
      <GripVertical :size="14" aria-hidden="true" />
    </span>
    <PaneControls
      :zoomable="zoomable"
      :zoomed="zoomed"
      :hidden-count="hiddenCount"
      :hidden-label="hiddenLabel"
      hidden-class="mx-0.5"
      :zoom-label="zoomLabel"
      :split-label="t('workspace.open.splitPane')"
      :close-label="t('workspace.open.closePane')"
      :current="null"
      @zoom="emit('zoom')"
      @split="(c) => emit('split', c)"
      @close="emit('close')"
    />
  </span>
</template>
