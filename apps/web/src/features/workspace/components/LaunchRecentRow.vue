<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Ellipsis } from 'lucide-vue-next'
import type { Component } from 'vue'
import type { MenuEntry } from '../../../core/lib/menu'
import ContextMenu from '../../../core/components/ui/ContextMenu.vue'
import { shortPath } from '../../../core/lib/format'

const props = defineProps<{ dir: string; label: string; icon: Component; recent: boolean; last: boolean; meta?: string }>()
const emit = defineEmits<{ launch: []; forget: [] }>()

const { t } = useI18n()
const menu = ref<{ at: DOMRect; trigger: HTMLElement | null } | null>(null)

const entries = (): MenuEntry[] => [
  { id: 'open', label: t('launcherV117.open') },
  { id: 'forget', label: t('launcherV117.forget') },
]

function openMenu(e: MouseEvent | KeyboardEvent): void {
  e.preventDefault()
  e.stopPropagation()
  const el = e.currentTarget as HTMLElement
  menu.value = { at: el.getBoundingClientRect(), trigger: el }
}

function pick(id: string): void {
  if (id === 'open') emit('launch')
  else if (id === 'forget') emit('forget')
}
</script>

<template>
  <li class="group relative">
    <button
      type="button"
      data-launch-row
      :data-launch-recent="recent ? '' : undefined"
      :data-launch-last="last ? '' : undefined"
      :data-dir="dir"
      class="group/row flex h-8 w-full min-w-0 cursor-pointer items-center gap-2 rounded-inner pr-8 pl-2 text-left text-sm text-ink hover:bg-fill focus-visible:bg-accent focus-visible:text-on-accent focus-visible:outline-none"
      :class="last ? 'bg-accent-soft' : ''"
      :title="dir"
      @click="emit('launch')"
      @keydown.delete="recent && emit('forget')"
      @keydown.shift.f10="recent && openMenu($event)"
    >
      <component :is="icon" :size="14" class="shrink-0 text-ink-muted group-focus-visible/row:text-on-accent" aria-hidden="true" />
      <span class="shrink-0 truncate font-medium">{{ label }}</span>
      <span class="min-w-0 truncate text-xs text-ink-faint group-focus-visible/row:text-on-accent">{{ shortPath(dir) }}</span>
      <kbd v-if="last" class="ml-auto shrink-0 rounded-[4px] border border-line px-1 text-2xs text-ink-muted group-focus-visible/row:text-on-accent" data-launch-enter>{{ t('launcherV117.enter') }}</kbd>
      <span v-if="meta" class="shrink-0 text-2xs text-ink-faint group-focus-visible/row:text-on-accent" :class="last ? '' : 'ml-auto'" data-launch-meta>{{ meta }}</span>
    </button>
    <button
      v-if="recent"
      type="button"
      class="absolute top-1.5 right-1.5 inline-flex size-5 cursor-pointer items-center justify-center rounded-[5px] text-ink-faint hover:bg-fill-strong hover:text-ink focus-visible:outline-2 focus-visible:outline-(--ccm-pane-accent)"
      :title="t('launcherV117.more', { name: label })"
      :aria-label="t('launcherV117.more', { name: label })"
      aria-haspopup="menu"
      data-launch-more
      tabindex="-1"
      @click="openMenu"
    >
      <Ellipsis :size="14" aria-hidden="true" />
    </button>
    <ContextMenu v-if="menu" :at="menu.at" :entries="entries()" :label="t('launcherV117.more', { name: props.label })" :trigger="menu.trigger" @pick="pick" @close="menu = null" />
  </li>
</template>
