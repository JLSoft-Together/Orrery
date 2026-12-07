<script setup lang="ts">
import { computed, inject } from 'vue'
import { useI18n } from 'vue-i18n'
import { Columns2 } from 'lucide-vue-next'
import { WS_VIEW } from '../../composables/view/useWorkspaceView'
import { stageDrag } from '../../composables/stage/useStageDrag'

const { t } = useI18n()
const ctx = inject(WS_VIEW)!

const zone = computed(() => {
  if (!stageDrag.value) return null
  const r = ctx.canvas.value?.getBoundingClientRect()
  if (!r || !r.width) return null
  return { left: `${r.left + r.width / 2}px`, top: `${r.top}px`, width: `${r.width / 2}px`, height: `${r.height}px` }
})
</script>

<template>
  <Teleport to="body">
    <div v-if="stageDrag && zone" class="pointer-events-none fixed inset-0 z-[60] cursor-grabbing" aria-hidden="true" data-stage-drag>
      <div
        class="absolute flex items-center justify-center rounded-card border-2 border-dashed text-sm font-medium transition-colors duration-(--ccm-dur-fast)"
        :class="stageDrag.over ? 'border-accent bg-accent-soft text-accent-ink' : 'border-line-strong bg-fill text-ink-muted'"
        :style="zone"
        data-stage-drop
      >
        <span class="inline-flex items-center gap-1.5"><Columns2 :size="14" aria-hidden="true" />{{ t('stageV118.dropBeside') }}</span>
      </div>
      <span
        class="ccm-menu absolute rounded-inner px-2 py-1 text-xs font-medium text-ink"
        :style="{ left: `${stageDrag.x + 12}px`, top: `${stageDrag.y + 8}px` }"
        data-stage-ghost
        >{{ stageDrag.name }}</span
      >
    </div>
  </Teleport>
</template>
