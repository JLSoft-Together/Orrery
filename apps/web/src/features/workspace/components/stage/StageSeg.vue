<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { Columns2, LayoutGrid, Square } from 'lucide-vue-next'
import SegmentedControl, { type NextSegment } from '../../../next/components/ui/SegmentedControl.vue'
import { segOf, type StageSeg } from '../../lib/stage'
import { useStageStore } from '../../stores/stage'
import { useWorkspaceStore } from '../../stores/workspace'

const props = defineProps<{ shown: number; single: boolean }>()
const emit = defineEmits<{ said: [text: string] }>()

const { t } = useI18n()
const stage = useStageStore()
const workspace = useWorkspaceStore()
const twoOk = computed(() => workspace.panes.length >= 2)

const options = computed<NextSegment<StageSeg>[]>(() => [
  { value: '1', icon: Square, label: t('stageV118.seg.one'), title: t('stageV118.seg.oneHint') },
  ...(props.single ? [] : [{ value: '2' as const, icon: Columns2, label: t('stageV118.seg.two'), title: twoOk.value ? t('stageV118.seg.twoHint') : t('stageV118.seg.twoNeeds'), disabled: !twoOk.value }]),
  { value: 'grid', icon: LayoutGrid, label: t('stageV118.seg.grid'), title: t('stageV118.seg.gridHint') },
])

const current = computed<StageSeg>({
  get: () => segOf(stage.mode, props.shown),
  set: (id) => {
    const same = id === 'grid' ? stage.mode === 'grid' : stage.mode === 'stage' && stage.count === (id === '2' ? 2 : 1) && id === current.value
    if (same) return
    if (id === 'grid') stage.setMode('grid')
    else stage.setCount(id === '2' ? 2 : 1)
    emit('said', t(id === 'grid' ? 'stageV118.said.grid' : id === '2' ? 'stageV118.seg.twoHint' : 'stageV118.said.one'))
  },
})
</script>

<template>
  <SegmentedControl v-model="current" class="shrink-0" :options="options" :label="t('stageV118.seg.label')" size="sm" data-stage-seg />
</template>
