<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Check, CircleCheck, Ellipsis, Sparkles, TriangleAlert } from 'lucide-vue-next'
import type { Rect } from '../../../core/lib/menu'
import { limitPct, type RowTags } from '../lib/accountView'
import ExpiryChip from './ExpiryChip.vue'

const props = defineProps<{
  email: string | null
  tags?: RowTags
  selected: boolean
  auto?: boolean
  autoEmail?: string | null
}>()
const emit = defineEmits<{ pick: []; relogin: []; menu: [at: Rect, trigger: HTMLElement | null] }>()

const { t } = useI18n()
const more = ref<HTMLElement | null>(null)

const title = computed(() => {
  if (props.auto) return t('accounts.auto')
  return props.email ?? t('accounts.thisMachine')
})
const limitText = computed(() => (props.tags?.limit ? t('accounts.limit', { pct: limitPct(props.tags.limit) }) : ''))
const showSystemTag = computed(() => !!props.tags?.system && !!props.email)

function openMenuAt(x: number, y: number): void {
  emit('menu', { left: x, right: x, top: y, bottom: y }, more.value)
}

function onContext(e: MouseEvent): void {
  if (props.auto) return
  e.preventDefault()
  openMenuAt(e.clientX, e.clientY)
}

function onMore(): void {
  const r = more.value?.getBoundingClientRect()
  if (r) emit('menu', { left: r.left, right: r.right, top: r.top, bottom: r.bottom }, more.value)
}
</script>

<template>
  <div
    class="group flex items-center gap-1 transition-colors duration-(--ccm-dur-fast)"
    :class="selected ? 'bg-accent-soft' : 'hover:bg-fill'"
    :data-account-row="auto ? 'auto' : (email ?? 'system')"
    @contextmenu="onContext"
  >
    <button
      type="button"
      role="radio"
      :aria-checked="selected"
      class="ccm-press flex min-h-11 min-w-0 flex-1 cursor-pointer items-center gap-2.5 px-3 py-1.5 text-left focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-accent"
      :title="auto ? t('accounts.autoHint') : (email ?? undefined)"
      @click="emit('pick')"
    >
      <span class="flex w-4 shrink-0 justify-center text-accent-ink" aria-hidden="true">
        <Check v-if="selected" :size="14" />
      </span>
      <Sparkles v-if="auto" :size="14" class="shrink-0 text-accent-ink" aria-hidden="true" />
      <TriangleAlert v-else-if="tags?.relogin" :size="14" class="shrink-0 text-warning" aria-hidden="true" />
      <CircleCheck v-else :size="14" class="shrink-0 text-success" aria-hidden="true" />
      <span class="flex min-w-0 flex-1 flex-wrap items-center gap-x-2 gap-y-0.5">
        <span class="min-w-0 basis-40 flex-1 text-sm break-all" :class="!auto && !email ? 'text-ink' : ''">
          {{ title }}
          <span v-if="auto" class="block text-2xs text-ink-muted break-normal">{{ autoEmail ? t('accounts.autoLabel', { email: autoEmail }) : t('accounts.autoHint') }}</span>
        </span>
        <span v-if="tags" class="flex min-w-0 flex-wrap items-center gap-x-2 text-2xs text-ink-muted">
          <span v-if="showSystemTag">{{ t('accounts.thisMachine') }}</span>
          <span v-if="tags.panes > 0" class="tabular-nums" data-account-panes>{{ t('accounts.panes', { n: tags.panes }, tags.panes) }}</span>
          <span v-if="limitText" class="tabular-nums" data-account-limit>{{ limitText }}</span>
          <ExpiryChip v-if="tags.expiry" :expiry="tags.expiry" />
          <span v-if="tags.relogin" class="font-medium text-warning" :title="t('accounts.expired')" data-account-relogin>{{ t('accounts.relogin') }}</span>
        </span>
      </span>
      <span v-if="selected" class="sr-only">{{ t('accounts.selected') }}</span>
    </button>
    <button
      v-if="tags?.expiry"
      type="button"
      class="ccm-btn shrink-0"
      :aria-label="t('accountsExpiry.signAgainFor', { email: email ?? t('accounts.thisMachine') })"
      data-account-expiry-relogin
      @click="emit('relogin')"
    >
      {{ t('accountsExpiry.signAgain') }}
    </button>
    <button
      v-if="!auto"
      ref="more"
      type="button"
      class="ccm-press mr-1 inline-flex size-9 shrink-0 cursor-pointer items-center justify-center rounded-inner text-ink-muted transition-colors duration-(--ccm-dur-fast) hover:bg-fill hover:text-ink focus-visible:outline-2 focus-visible:outline-accent"
      :aria-label="t('accounts.more', { email: email ?? t('accounts.thisMachine') })"
      aria-haspopup="menu"
      data-account-more
      @click="onMore"
    >
      <Ellipsis :size="16" aria-hidden="true" />
    </button>
  </div>
</template>
