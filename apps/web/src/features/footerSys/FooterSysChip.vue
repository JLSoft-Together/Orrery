<script setup lang="ts">
import { computed, onBeforeUnmount, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleAlert, TriangleAlert } from 'lucide-vue-next'
import { useResourcesStore } from '../resources/stores/resources'
import { useSettingsStore } from '../../core/stores/settings'
import { sysLevel, sysPct, sysTips, type SysLevel } from './format'
import { slotCap, slotLevel, slotTip, type SlotProject } from './slots'
import { useSysStatsStore } from './store'

const props = defineProps<{ slotsUsed?: number; slotProjects?: SlotProject[] }>()

const { t, locale } = useI18n()
const settings = useSettingsStore()
const stats = useSysStatsStore()
const resources = useResourcesStore()

let running = false
function sync(on: boolean): void {
  if (on === running) return
  running = on
  if (on) stats.start()
  else stats.stop()
}
watch(() => settings.footerSys, sync, { immediate: true })
onBeforeUnmount(() => sync(false))

const cpu = computed(() => sysPct(stats.sample?.cpu ?? null))
const ram = computed(() => sysPct(stats.sample?.ram ?? null))
const cap = computed(() => (stats.sample ? slotCap(stats.sample.threads, stats.sample.totalBytes) : 0))
const used = computed(() => props.slotsUsed ?? 0)
const slotShown = computed(() => cap.value > 0 && used.value > 0)
const slotLvl = computed(() => slotLevel(used.value, cap.value))
const show = computed(() => settings.footerSys && (cpu.value !== null || ram.value !== null))
const tip = computed(() => {
  if (!stats.sample) return ''
  const tips = sysTips(stats.sample, locale.value, t)
  const lines = [tips.cpu, tips.ram]
  if (slotShown.value) lines.push(t('footerSys.slotTip', { detail: slotTip(used.value, cap.value, props.slotProjects ?? []) }))
  return lines.filter(Boolean).join('\n')
})
const aria = computed(() => `${t('footerSys.aria')}: ${tip.value.replaceAll('\n', ', ')}`)

const tone = (l: SysLevel): string => (l === 'high' ? 'font-semibold text-danger' : l === 'warn' ? 'font-semibold text-warning' : 'text-ink')
</script>

<template>
  <button
    v-if="show"
    type="button"
    class="ccm-press inline-flex h-[18px] shrink-0 cursor-pointer items-center gap-[5px] self-center whitespace-nowrap rounded-[6px] border border-line px-1.5 font-mono text-2xs tabular-nums transition-colors duration-(--ccm-dur-fast) hover:bg-fill focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent"
    :title="tip"
    :aria-label="aria"
    data-footer-sys
    @click="resources.show()"
  >
    <template v-if="cpu !== null">
      <span class="text-[9px] font-semibold uppercase tracking-wide text-ink-muted">{{ t('footerSys.cpu') }}</span>
      <span class="inline-flex items-center gap-0.5" :class="tone(sysLevel(cpu))" :data-sys-level="sysLevel(cpu)" data-sys-cpu>
        <CircleAlert v-if="sysLevel(cpu) === 'high'" :size="10" aria-hidden="true" />
        <TriangleAlert v-else-if="sysLevel(cpu) === 'warn'" :size="10" aria-hidden="true" />{{ cpu }}%
      </span>
    </template>
    <span v-if="cpu !== null && ram !== null" class="h-2.5 w-px bg-line-strong" aria-hidden="true" />
    <template v-if="ram !== null">
      <span class="text-[9px] font-semibold uppercase tracking-wide text-ink-muted">{{ t('footerSys.ram') }}</span>
      <span class="inline-flex items-center gap-0.5" :class="tone(sysLevel(ram))" :data-sys-level="sysLevel(ram)" data-sys-ram>
        <CircleAlert v-if="sysLevel(ram) === 'high'" :size="10" aria-hidden="true" />
        <TriangleAlert v-else-if="sysLevel(ram) === 'warn'" :size="10" aria-hidden="true" />{{ ram }}%
      </span>
    </template>
    <template v-if="slotShown">
      <span class="h-2.5 w-px bg-line-strong" aria-hidden="true" />
      <span class="text-[9px] font-semibold uppercase tracking-wide text-ink-muted">{{ t('footerSys.slot') }}</span>
      <span class="inline-flex items-center gap-0.5" :class="tone(slotLvl)" :data-sys-level="slotLvl" data-sys-slot>
        <CircleAlert v-if="slotLvl === 'high'" :size="10" aria-hidden="true" />
        <TriangleAlert v-else-if="slotLvl === 'warn'" :size="10" aria-hidden="true" />{{ used }}/{{ cap }}
      </span>
    </template>
  </button>
</template>
