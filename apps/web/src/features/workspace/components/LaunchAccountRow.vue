<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Sparkles } from 'lucide-vue-next'
import { pickedAccountId } from '../lib/paneAccount'
import { AUTO_PICK, canAuto, showSwitcher, useAccountsStore, type AccountProvider } from '@features/accounts'

const props = defineProps<{ provider: AccountProvider; modelValue: string | null }>()
const emit = defineEmits<{ 'update:modelValue': [id: string] }>()

const { t } = useI18n()
const accounts = useAccountsStore()
accounts.startWatching()
const root = ref<HTMLElement | null>(null)

const group = computed(() => accounts.groups[props.provider])
const visible = computed(() => showSwitcher(group.value))
const current = computed(() => {
  const id = props.modelValue
  return id && (id === AUTO_PICK ? canAuto(group.value) : group.value.list.some((a) => a.id === id)) ? id : pickedAccountId(group.value)
})
const options = computed(() => [
  ...(canAuto(group.value) ? [{ id: AUTO_PICK, label: t('accounts.auto'), letter: '' }] : []),
  ...group.value.list.map((a, i) => ({ id: a.id, label: a.email ?? t('accounts.thisMachine'), letter: String.fromCharCode(65 + (i % 26)) })),
])

function move(step: number, e: KeyboardEvent): void {
  const list = options.value
  const at = list.findIndex((o) => o.id === current.value)
  const next = list[(at + step + list.length) % list.length]
  if (!next) return
  e.preventDefault()
  e.stopPropagation()
  emit('update:modelValue', next.id)
  void Promise.resolve().then(() => root.value?.querySelector<HTMLElement>(`[data-launch-account="${next.id}"]`)?.focus())
}
</script>

<template>
  <div v-if="visible" ref="root" class="flex min-w-0 flex-col gap-1 px-1" data-launch-account-row>
    <span id="launch-account-label" class="text-2xs font-semibold text-ink-faint">{{ t('launcherV116.account') }}</span>
    <div role="radiogroup" aria-labelledby="launch-account-label" class="flex min-w-0 flex-wrap gap-1" @keydown.right="move(1, $event)" @keydown.down.stop="move(1, $event)" @keydown.left="move(-1, $event)" @keydown.up.stop="move(-1, $event)">
      <button
        v-for="o in options"
        :key="o.id"
        type="button"
        role="radio"
        :aria-checked="current === o.id"
        :tabindex="current === o.id ? 0 : -1"
        :data-launch-account="o.id"
        :title="o.label"
        class="ccm-chip inline-flex h-6 max-w-full min-w-0 cursor-pointer items-center gap-1 rounded-full border px-2 text-2xs focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-(--ccm-pane-accent)"
        :class="current === o.id ? 'border-(--ccm-pane-accent) bg-[color-mix(in_srgb,var(--ccm-pane-accent)_14%,transparent)] text-ink' : 'border-line text-ink-muted hover:bg-fill'"
        @click="emit('update:modelValue', o.id)"
      >
        <Sparkles v-if="o.id === AUTO_PICK" :size="11" class="shrink-0" aria-hidden="true" />
        <span v-else class="inline-flex size-3.5 shrink-0 items-center justify-center rounded-full bg-fill-strong text-[9px] font-semibold text-ink" aria-hidden="true">{{ o.letter }}</span>
        <span class="min-w-0 truncate">{{ o.label }}</span>
      </button>
    </div>
  </div>
</template>
