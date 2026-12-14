<script setup lang="ts">
import { Eye, MessageSquare } from 'lucide-vue-next'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Role } from '../lib/role'

const props = defineProps<{ role: Role }>()
const { t } = useI18n()

const meta = computed(() => (props.role === 'view' ? { icon: Eye, text: t('role.view'), hint: t('role.viewHint') } : props.role === 'chat' ? { icon: MessageSquare, text: t('role.chat'), hint: t('role.chatHint') } : null))
</script>

<template>
  <span v-if="meta" class="role" role="status" :title="meta.hint" :aria-label="meta.hint" data-testid="role-chip" :data-role="role">
    <component :is="meta.icon" :size="14" :stroke-width="2.2" aria-hidden="true" />
    <span>{{ meta.text }}</span>
  </span>
</template>

<style scoped>
.role {
  display: inline-flex;
  flex-shrink: 0;
  align-items: center;
  gap: 5px;
  padding: 3px 10px;
  border-radius: var(--radius-chip);
  border: 1px solid color-mix(in srgb, currentColor 38%, transparent);
  color: var(--ccm-waiting);
  font-size: 0.8125rem;
  font-weight: 600;
  white-space: nowrap;
}
</style>
