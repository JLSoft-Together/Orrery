<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Moon, Play } from 'lucide-vue-next'
import type { PtyPreset } from '@ccm/shared'
import { BOOT_SLOW_MS } from '../../lib/paneBoot'

defineProps<{ booting: boolean; bootMs: number; preset: PtyPreset; parked: boolean; resume: boolean; dim: boolean; scanNotice: string | null }>()
const emit = defineEmits<{ wake: [] }>()

const { t } = useI18n()
</script>

<template>
  <Transition name="ccm-fade">
    <div v-if="booting" class="absolute inset-0 z-11 flex items-center justify-center rounded-card bg-well p-4" data-pane-boot>
      <div class="flex max-w-80 flex-col items-center gap-3 text-center" role="status" aria-live="polite">
        <span class="ccm-boot-orbit" aria-hidden="true"><span class="ccm-boot-sun" /><span class="ccm-boot-arm"><span class="ccm-boot-planet" /></span></span>
        <p class="text-sm font-medium text-ink tabular-nums">
          {{ bootMs >= BOOT_SLOW_MS ? t('paneV93.boot.slow', { agent: t(`workspace.preset.${preset}`), s: Math.floor(bootMs / 1000) }) : t('paneV93.boot.starting', { agent: t(`workspace.preset.${preset}`) }) }}
        </p>
        <p v-if="bootMs >= BOOT_SLOW_MS" class="text-xs text-ink-muted">{{ t('paneV93.boot.hint') }}</p>
      </div>
    </div>
  </Transition>
  <Transition name="ccm-fade">
    <div v-if="parked" class="absolute inset-0 z-11 flex items-center justify-center rounded-card bg-well p-4" data-pane-parked>
      <div class="flex max-w-80 flex-col items-center gap-2 text-center">
        <Moon :size="20" class="text-ink-faint" aria-hidden="true" />
        <p class="text-sm font-semibold text-ink">{{ t('workspace.parked.title') }}</p>
        <p class="text-xs text-ink-muted">{{ t('workspace.parked.hint') }}</p>
        <button type="button" class="ccm-btn ccm-btn-primary mt-1" data-pane-wake @click="emit('wake')">
          <Play :size="14" aria-hidden="true" />{{ resume ? t('workspace.parked.resume') : t('workspace.parked.start') }}
        </button>
      </div>
    </div>
  </Transition>
  <div
    class="pointer-events-none absolute inset-0 z-12 rounded-card bg-well transition-opacity duration-(--ccm-dur-base) ease-out-quint"
    :class="dim ? 'opacity-45' : 'opacity-0'"
    :data-on="dim || undefined"
    data-pane-dim
    aria-hidden="true"
  />
  <Transition name="ccm-fade">
    <p v-if="scanNotice" class="ccm-sheet pointer-events-none absolute bottom-3 left-1/2 z-13 max-w-[90%] -translate-x-1/2 truncate px-3 py-1.5 text-xs text-ink" role="status" data-term-scan-notice>
      {{ scanNotice }}
    </p>
  </Transition>
</template>
