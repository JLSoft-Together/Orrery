<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Cpu, EyeOff } from 'lucide-vue-next'
import type { OriginFilter } from '../lib/sessionOrigin'
import { useOriginFilterStore } from '../stores/originFilter'
import SegmentedControl from './ui/SegmentedControl.vue'

const props = defineProps<{ counts?: Record<OriginFilter, number> | null; allowPurge?: boolean }>()
const model = defineModel<OriginFilter>({ required: true })

const { t } = useI18n()
const origin = useOriginFilterStore()
const asking = ref(false)

const options = computed(() =>
  (['all', 'mine', 'machine'] as const).map((value) => ({
    value,
    label: props.counts ? `${t(`originV121.${value}`)} ${props.counts[value]}` : t(`originV121.${value}`),
    title: value === 'machine' ? t('originV121.machineHint') : undefined,
  })),
)

function confirm(): void {
  origin.purgeOld()
  asking.value = false
}
</script>

<template>
  <div class="flex flex-wrap items-center gap-2" data-origin-chips>
    <SegmentedControl v-model="model" :options="options" :label="t('originV121.label')" />
    <template v-if="allowPurge">
      <span v-if="origin.purgedBefore !== null" class="inline-flex items-center gap-1.5 text-xs text-ink-muted" role="status">
        <EyeOff :size="14" class="shrink-0" aria-hidden="true" />{{ t('originV121.purged') }}
        <button type="button" class="ccm-btn h-6 px-2 text-xs" @click="origin.restorePurged()">{{ t('originV121.restore') }}</button>
      </span>
      <span v-else-if="asking" class="inline-flex flex-wrap items-center gap-1.5 text-xs text-ink-muted" role="alertdialog" :aria-label="t('originV121.purgeAsk')">
        {{ t('originV121.purgeAsk') }}
        <button type="button" class="ccm-btn ccm-btn-primary h-6 px-2 text-xs" @click="confirm">{{ t('originV121.purgeYes') }}</button>
        <button type="button" class="ccm-btn h-6 px-2 text-xs" @click="asking = false">{{ t('originV121.purgeNo') }}</button>
      </span>
      <button v-else-if="model !== 'mine'" type="button" class="ccm-btn h-7 gap-1 text-xs" @click="asking = true">
        <Cpu :size="14" aria-hidden="true" />{{ t('originV121.purge') }}
      </button>
    </template>
  </div>
</template>
