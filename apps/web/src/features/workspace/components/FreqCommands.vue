<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Eye, EyeOff, Pin, PinOff } from 'lucide-vue-next'
import type { MenuEntry, Rect } from '../../../core/lib/menu'
import ContextMenu from '../../../core/components/ui/ContextMenu.vue'
import type { FreqChip } from '../lib/freqCommands'

const props = defineProps<{ chips: FreqChip[]; hiddenCount: number }>()
const emit = defineEmits<{ fill: [cmd: string, run: boolean]; pin: [cmd: string]; hide: [cmd: string]; showHidden: [] }>()

const { t } = useI18n()
const menu = ref<{ at: Rect; chip: FreqChip; trigger: HTMLElement } | null>(null)

const entries = computed<MenuEntry[]>(() => {
  const chip = menu.value?.chip
  if (!chip) return []
  const out: MenuEntry[] = [
    { id: 'pin', label: chip.pinned ? t('freqCmd.unpin') : t('freqCmd.pin'), icon: chip.pinned ? PinOff : Pin },
    { id: 'hide', label: t('freqCmd.hide'), icon: EyeOff },
  ]
  if (props.hiddenCount) out.push({ separator: true }, { id: 'showHidden', label: t('freqCmd.showHidden', { n: props.hiddenCount }, props.hiddenCount), icon: Eye })
  return out
})

function open(chip: FreqChip, el: HTMLElement): void {
  const r = el.getBoundingClientRect()
  menu.value = { at: { left: r.left, right: r.right, top: r.top, bottom: r.bottom }, chip, trigger: el }
}

function onContext(e: MouseEvent, chip: FreqChip): void {
  e.preventDefault()
  const el = e.currentTarget as HTMLElement
  const at = { left: e.clientX, right: e.clientX, top: e.clientY, bottom: e.clientY }
  menu.value = { at, chip, trigger: el }
}

function onKey(e: KeyboardEvent, chip: FreqChip): void {
  if (e.key === 'ContextMenu' || (e.key === 'F10' && e.shiftKey)) {
    e.preventDefault()
    open(chip, e.currentTarget as HTMLElement)
  }
}

function pick(id: string): void {
  const chip = menu.value?.chip
  menu.value = null
  if (id === 'showHidden') return emit('showHidden')
  if (!chip) return
  if (id === 'pin') emit('pin', chip.cmd)
  else if (id === 'hide') emit('hide', chip.cmd)
}

function close(): void {
  const el = menu.value?.trigger
  menu.value = null
  if (el?.isConnected) el.focus()
}
</script>

<template>
  <div class="flex min-w-0 shrink-0 items-center gap-1.5 overflow-hidden px-2 pb-1.5 pt-0.5" role="group" :aria-label="t('freqCmd.label')" data-freq-cmds>
    <span class="shrink-0 text-2xs text-ink-faint">{{ t('freqCmd.title') }}</span>
    <button
      v-for="c in chips"
      :key="c.cmd"
      type="button"
      class="inline-flex h-5 min-w-0 max-w-64 shrink cursor-pointer items-center gap-1 rounded-inner bg-[var(--ccm-control)] px-1.5 font-mono text-2xs text-ink-muted transition-colors duration-(--ccm-dur-fast) hover:bg-fill hover:text-ink focus-visible:outline-2 focus-visible:outline-focus"
      :title="t('freqCmd.chipTitle', { cmd: c.cmd })"
      :aria-label="t('freqCmd.chipLabel', { cmd: c.cmd, n: c.count })"
      data-freq-chip
      :data-pinned="c.pinned || undefined"
      @mousedown.prevent
      @click="emit('fill', c.cmd, $event.shiftKey)"
      @contextmenu="onContext($event, c)"
      @keydown="onKey($event, c)"
    >
      <Pin v-if="c.pinned" :size="10" class="shrink-0 text-accent-ink" aria-hidden="true" />
      <span class="truncate">{{ c.cmd }}</span>
      <span v-if="c.count > 1" class="shrink-0 tabular-nums text-ink-faint">×{{ c.count }}</span>
    </button>
    <button
      v-if="!chips.length && hiddenCount"
      type="button"
      class="inline-flex h-5 shrink-0 cursor-pointer items-center gap-1 rounded-inner bg-[var(--ccm-control)] px-1.5 text-2xs text-ink-muted transition-colors duration-(--ccm-dur-fast) hover:bg-fill hover:text-ink focus-visible:outline-2 focus-visible:outline-focus"
      data-freq-restore
      @mousedown.prevent
      @click="emit('showHidden')"
    >
      <Eye :size="10" aria-hidden="true" />{{ t('freqCmd.restore', { n: hiddenCount }, hiddenCount) }}
    </button>
    <ContextMenu v-if="menu" :at="menu.at" :entries="entries" :label="t('freqCmd.menuLabel')" :trigger="menu.trigger" @pick="pick" @close="close" />
  </div>
</template>
