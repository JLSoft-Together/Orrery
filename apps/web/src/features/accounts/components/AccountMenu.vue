<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { LogIn, Trash2 } from 'lucide-vue-next'
import ContextMenu from '../../../core/components/ui/ContextMenu.vue'
import type { MenuEntry, Rect } from '../../../core/lib/menu'
import { SYSTEM_ID } from '../lib/accountView'

const props = defineProps<{ at: Rect; trigger: HTMLElement | null; accountId: string; email: string | null }>()
const emit = defineEmits<{ relogin: []; remove: []; close: [] }>()

const { t } = useI18n()
const isSystem = computed(() => props.accountId === SYSTEM_ID)

const entries = computed<MenuEntry[]>(() => [
  { id: 'relogin', label: t('accounts.relogin'), icon: LogIn },
  { separator: true },
  { id: 'remove', label: t('accounts.remove'), icon: Trash2, disabled: isSystem.value, hint: isSystem.value ? t('accounts.systemNoRemove') : undefined },
])

function pick(id: string): void {
  if (id === 'relogin') emit('relogin')
  else if (id === 'remove') emit('remove')
}
</script>

<template>
  <ContextMenu :at="at" :entries="entries" :label="t('accounts.more', { email: email ?? t('accounts.thisMachine') })" :trigger="trigger" @pick="pick" @close="emit('close')" />
</template>
