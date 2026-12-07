<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { FolderOpen, LoaderCircle, LogIn } from 'lucide-vue-next'
import type { ResumeAction } from '../lib/resumeAction'

defineProps<{ reason: string; action: ResumeAction | null; busy?: boolean }>()
defineEmits<{ run: [] }>()
const { t } = useI18n()
</script>

<template>
  <p class="mt-1 flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1 text-xs text-warning" data-history-resume-note>
    <span class="min-w-0 truncate">{{ reason }}</span>
    <button v-if="action" type="button" class="ccm-btn h-6 gap-1 px-2! text-2xs" :disabled="busy" data-history-resume-action :data-action="action" @click="$emit('run')">
      <LoaderCircle v-if="busy" :size="11" class="ccm-spin" aria-hidden="true" />
      <FolderOpen v-else-if="action === 'chooseFolder'" :size="11" aria-hidden="true" />
      <LogIn v-else :size="11" aria-hidden="true" />
      {{ busy ? t('historyV117.resuming') : action === 'chooseFolder' ? t('historyV117.chooseFolder') : t('historyV117.goToPane') }}
    </button>
  </p>
</template>
