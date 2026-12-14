<script setup lang="ts">
import { computed, defineAsyncComponent, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { TriangleAlert } from 'lucide-vue-next'
import { formatBytes } from '../../resources/lib/resources'
import { useHeavyLoad } from '../composables/useHeavyLoad'

const HeavyDialog = defineAsyncComponent(() => import('./HeavyDialog.vue'))

const { t, locale } = useI18n()
const load = useHeavyLoad()
const open = ref(false)

const label = computed(() =>
  load.sessionBytes.value !== null && load.sessionBytes.value > 0
    ? t('heavy.chip', { size: formatBytes(load.sessionBytes.value, locale.value) })
    : t('heavy.chipPanes', { n: load.ptyCount.value }),
)
</script>

<template>
  <button
    v-if="load.heavy.value"
    type="button"
    class="ccm-press inline-flex h-[18px] shrink-0 cursor-pointer items-center gap-1 self-center whitespace-nowrap rounded-[6px] border border-warning px-1.5 font-mono text-2xs font-semibold tabular-nums text-warning transition-colors duration-(--ccm-dur-fast) hover:bg-warning-soft focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent"
    :aria-label="t('heavy.chipAria')"
    :title="t('heavy.chipAria')"
    aria-haspopup="dialog"
    :aria-expanded="open"
    data-heavy-chip
    @click="open = true"
  >
    <TriangleAlert :size="10" aria-hidden="true" />{{ label }}
  </button>
  <HeavyDialog v-if="open" @close="open = false" />
</template>
