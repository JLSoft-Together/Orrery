<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { isMac } from '../../../core/lib/platform'
import { useUiStore } from '../../../core/stores/ui'
import { paletteShortcutText } from '../../shortcuts/lib/shortcuts'

withDefaults(defineProps<{ variant?: 'chip' | 'line' }>(), { variant: 'chip' })

const { t } = useI18n()
const ui = useUiStore()
const keys = computed(() => paletteShortcutText(isMac))
</script>

<template>
  <button
    v-if="variant === 'chip'"
    type="button"
    class="inline-flex shrink-0 cursor-pointer items-center gap-1.5 whitespace-nowrap rounded-control px-1.5 py-0.5 outline-none transition-colors duration-(--ccm-dur-instant) hover:bg-accent-soft focus-visible:ring-2 focus-visible:ring-accent"
    :title="t('v117.palette.tip', { keys })"
    :aria-label="t('v117.palette.tip', { keys })"
    data-palette-hint
    @click="ui.paletteOpen = true"
  >
    <span class="hidden lg:inline" data-palette-hint-label>{{ t('v117.palette.label') }}</span>
    <kbd class="ccm-next-kbd rounded-sm border border-current px-1 text-2xs font-normal opacity-80" data-palette-hint-keys>{{ keys }}</kbd>
  </button>
  <p v-else class="flex items-center justify-center gap-1.5 text-xs text-ink-muted" data-palette-hint-line>
    <kbd class="ccm-next-kbd rounded-sm border border-current px-1 text-2xs font-normal opacity-80">{{ keys }}</kbd>
    <span>{{ t('v117.palette.line') }}</span>
  </p>
</template>
