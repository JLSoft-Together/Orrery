<script setup lang="ts">
import { computed, type Component } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleCheck, FilePlus2, GitCompare, LoaderCircle } from 'lucide-vue-next'
import type { GitPill } from '../../files/lib/hoverPreview'
import type { HoverPreview } from '../composables/useFileHoverPreview'

const props = defineProps<{ preview: HoverPreview }>()
const emit = defineEmits<{ open: []; diff: []; copy: []; enter: []; leave: [] }>()

const { t } = useI18n()

const PILL: Record<GitPill, { icon: Component; cls: string }> = {
  modified: { icon: GitCompare, cls: 'ccm-chip-warning text-diff-mod' },
  new: { icon: FilePlus2, cls: 'ccm-chip-working text-diff-add' },
  clean: { icon: CircleCheck, cls: 'ccm-chip-quiet text-ink-muted' },
}

const style = computed(() => {
  const p = props.preview.place
  return { left: `${p.left}px`, top: p.top === undefined ? undefined : `${p.top}px`, bottom: p.bottom === undefined ? undefined : `${p.bottom}px` }
})
const gutter = computed(() => String(Math.max(...props.preview.rows.map((r) => r.n), 0)).length)
</script>

<template>
  <div
    class="ccm-menu fixed z-50 flex w-[26rem] max-w-[calc(100vw-1rem)] flex-col gap-2 p-2"
    :style="style"
    role="dialog"
    :aria-label="t('fileHover.title', { name: preview.label })"
    data-file-hover
    @mouseenter="emit('enter')"
    @mouseleave="emit('leave')"
  >
    <div class="flex min-w-0 items-center gap-2 px-1">
      <span class="min-w-0 truncate text-sm font-semibold text-ink" :title="preview.path">{{ preview.label }}</span>
      <span v-if="preview.line" class="shrink-0 text-2xs text-ink-muted tabular-nums">{{ t('fileHover.line', { n: preview.line }) }}</span>
      <span v-if="preview.pill" class="ccm-chip ml-auto inline-flex h-5 shrink-0 items-center gap-1 rounded-full px-2 text-2xs font-medium" :class="PILL[preview.pill].cls" :data-hover-pill="preview.pill">
        <component :is="PILL[preview.pill].icon" :size="12" aria-hidden="true" />{{ t(`fileHover.pill.${preview.pill}`) }}
      </span>
    </div>
    <div class="min-h-12 overflow-hidden rounded-inner bg-fill py-1 font-mono text-2xs leading-[1.5]" data-hover-code>
      <p v-if="preview.loading" class="flex items-center gap-1.5 px-2 py-2 text-ink-muted"><LoaderCircle :size="12" class="animate-spin" aria-hidden="true" />{{ t('fileHover.loading') }}</p>
      <p v-else-if="preview.unavailable" class="px-2 py-2 font-sans text-ink-muted" data-hover-unavailable>{{ t(`fileHover.unavailable.${preview.unavailable}`) }}</p>
      <template v-else>
        <div v-for="row in preview.rows" :key="row.n" class="flex min-w-0 gap-2 px-2" :class="row.hit ? 'bg-accent-soft text-ink' : 'text-ink-muted'" :data-hover-hit="row.hit ? '1' : undefined">
          <span class="shrink-0 text-right text-ink-faint tabular-nums select-none" :style="{ minWidth: `${gutter}ch` }">{{ row.n }}</span>
          <span class="min-w-0 flex-1 truncate whitespace-pre">{{ row.text }}</span>
        </div>
      </template>
    </div>
    <div class="flex items-center gap-1.5">
      <button type="button" class="ccm-btn" data-hover-open @click="emit('open')">{{ t('fileHover.open') }}</button>
      <button v-if="preview.pill === 'modified' && preview.root" type="button" class="ccm-btn" data-hover-diff @click="emit('diff')">{{ t('fileHover.diff') }}</button>
      <button type="button" class="ccm-btn" data-hover-copy @click="emit('copy')">{{ t('fileHover.copy') }}</button>
    </div>
  </div>
</template>
