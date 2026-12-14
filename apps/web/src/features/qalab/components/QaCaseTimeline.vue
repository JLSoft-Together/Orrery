<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { QaTimelineItem } from '@ccm/shared'
import { clock, timelinePct } from '../lib/qaLab'

defineProps<{ items: QaTimelineItem[]; duration: number; segMs?: number }>()
const { t } = useI18n()
</script>

<template>
  <div class="flex flex-col gap-1" data-qa-timeline>
    <div class="relative h-6 w-full rounded-inner bg-fill" role="img" :aria-label="t('qaLab.case.timelineLabel', { n: items.length, d: clock(duration) })">
      <template v-if="segMs && duration > segMs">
        <span v-for="n in Math.floor(duration / segMs)" :key="`s${n}`" class="absolute inset-y-1 w-px bg-line" :style="{ left: `${timelinePct(n * segMs, duration)}%` }" aria-hidden="true" />
      </template>
      <span
        v-for="(it, i) in items"
        :key="i"
        class="absolute top-0 h-full w-0.5 -translate-x-1/2"
        :class="it.type === 'crash' ? 'bg-st-error' : 'bg-accent'"
        :style="{ left: `${timelinePct(it.ms, duration)}%` }"
        :title="`${clock(it.ms)} ${t(`qaLab.case.kind.${it.type}`)} ${it.label ?? ''}`"
        :data-qa-tick="it.type"
      />
    </div>
    <div class="flex justify-between text-2xs text-ink-faint"><span>00:00</span><span>{{ clock(duration) }}</span></div>
    <ul v-if="items.length" class="flex flex-col gap-0.5">
      <li v-for="(it, i) in items" :key="i" class="flex min-w-0 items-center gap-1.5">
        <span class="font-mono text-2xs text-ink-faint">{{ clock(it.ms) }}</span>
        <span class="inline-flex shrink-0 items-center gap-1 font-medium" :class="it.type === 'crash' ? 'text-st-error' : 'text-accent'">
          <span class="size-1.5 rounded-full" :class="it.type === 'crash' ? 'bg-st-error' : 'bg-accent'" aria-hidden="true" />{{ t(`qaLab.case.kind.${it.type}`) }}
        </span>
        <span class="min-w-0 flex-1 truncate text-ink-muted">{{ it.label }}</span>
      </li>
    </ul>
  </div>
</template>
