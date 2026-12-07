<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Lock } from 'lucide-vue-next'
import EmptyState from '../../../core/components/EmptyState.vue'
import type { PageLock } from '../lib/pageLock'

defineProps<{ lock: PageLock }>()
defineEmits<{ go: [] }>()
const { t } = useI18n()
</script>

<template>
  <div class="ccm-group flex justify-center overflow-hidden" role="status" data-settings-locked>
    <EmptyState :title="t('v117set.lock.title')" :hint="t(lock.reasonKey)" :icon="Lock">
      <template #actions>
        <button type="button" class="ccm-btn ccm-btn-primary" data-settings-locked-action @click="$emit('go')">{{ t(lock.actionKey) }}</button>
      </template>
    </EmptyState>
  </div>
</template>
