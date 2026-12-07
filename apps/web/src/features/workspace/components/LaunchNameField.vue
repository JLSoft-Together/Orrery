<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { isSessionName, SESSION_NAME_MAX } from '../lib/sessionName'

const model = defineModel<string>({ required: true })
const emit = defineEmits<{ submit: [] }>()

const { t } = useI18n()
const bad = computed(() => model.value !== '' && !isSessionName(model.value))
</script>

<template>
  <label class="flex min-w-0 flex-col gap-1 px-1" data-launch-name-row>
    <span class="text-2xs font-semibold text-ink-faint">{{ t('launcherV117.nameLabel') }}</span>
    <input
      v-model="model"
      type="text"
      data-launch-name
      :maxlength="SESSION_NAME_MAX"
      :placeholder="t('launcherV117.namePlaceholder')"
      :aria-invalid="bad"
      class="ccm-field h-7 text-xs"
      @keydown.enter.prevent="!bad && emit('submit')"
    />
    <span v-if="bad" class="text-2xs text-danger" role="status" data-launch-name-error>{{ t('launcherV117.nameInvalid') }}</span>
  </label>
</template>
