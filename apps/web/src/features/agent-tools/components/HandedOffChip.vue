<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { ArrowRightLeft, X } from 'lucide-vue-next'
import { now } from '../../../core/lib/format'
import { useWorkspaceStore } from '../../workspace/stores/workspace'
import { handedOffState } from '../lib/handoffMove'

const props = defineProps<{ paneKey: string }>()

const { t } = useI18n()
const workspace = useWorkspaceStore()

const pane = computed(() => workspace.panes.find((p) => p.key === props.paneKey))
const state = computed(() => handedOffState(pane.value?.handedOffAt, now.value))
const label = computed(() => (state.value === 'expired' ? t('handoffMoveV122.handedOffDone') : t('handoffMoveV122.handedOff')))
const tip = computed(() => (state.value === 'expired' ? t('handoffMoveV122.handedOffDoneTip') : t('handoffMoveV122.handedOffTip')))

function closePane(): void {
  workspace.requestClose([props.paneKey], () => true)
}
</script>

<template>
  <span v-if="state !== 'none'" class="inline-flex min-w-0 shrink items-center gap-0.5" data-pane-chip :data-handed-off="state">
    <span
      class="inline-flex h-5 max-w-full min-w-6 items-center gap-1 rounded-inner px-1.5 text-2xs font-medium whitespace-nowrap"
      :class="state === 'expired' ? 'bg-warning-soft text-warning' : 'bg-fill text-ink-muted'"
      :title="tip"
      :aria-label="`${label}. ${tip}`"
    >
      <ArrowRightLeft :size="12" class="shrink-0" aria-hidden="true" />
      <span class="min-w-0 truncate @max-[520px]:hidden">{{ label }}</span>
    </span>
    <button
      v-if="state === 'expired'"
      type="button"
      class="inline-flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-inner text-ink-muted transition-colors duration-(--ccm-dur-fast) hover:bg-fill-strong hover:text-ink"
      :title="t('handoffMoveV122.handedOffClose')"
      :aria-label="t('handoffMoveV122.handedOffClose')"
      data-handed-off-close
      @click="closePane"
    >
      <X :size="12" aria-hidden="true" />
    </button>
  </span>
</template>
