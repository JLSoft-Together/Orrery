<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { ChevronRight, FolderPlus, Plus } from 'lucide-vue-next'
import { projectLabel } from '../lib/telegram'
import { useTelegramStore } from '../stores/telegram'
import { useTopicMap } from '../composables/useTopicMap'
import AppSelect from '../../../core/components/AppSelect.vue'

const { t } = useI18n()
const tg = useTelegramStore()
const { newProject, newTopic, projectOptions, chooseProject, chatTopicOptions, addRoute, creating, createTopic, link, linkView, parsedLink, addByLink } = useTopicMap()
</script>

<template>
  <div class="flex flex-col gap-2 border-t border-line px-3 py-2" data-telegram-add>
    <div class="flex flex-wrap items-center gap-2">
      <AppSelect
        :model-value="newProject"
        :options="projectOptions"
        :label="t('telegram.project')"
        :display="newProject ? projectLabel(newProject) : t('telegram.projectPick')"
        size="sm"
        class="min-w-0"
        data-telegram-add-project
        @update:model-value="chooseProject"
      />
      <template v-if="tg.chat">
        <AppSelect v-model="newTopic" :options="chatTopicOptions" :label="t('telegram.topic')" size="sm" class="min-w-0" data-telegram-add-topic />
        <button type="button" class="ccm-btn" :disabled="!newProject" data-telegram-add-route @click="addRoute">
          <Plus :size="13" aria-hidden="true" />{{ t('telegram.add') }}
        </button>
        <button
          v-if="tg.chat.canManageTopics"
          type="button"
          class="ccm-btn-plain text-xs"
          :disabled="!newProject || creating !== null"
          :title="t('telegram.createTopicTitle')"
          data-telegram-add-create
          @click="newProject && createTopic(newProject)"
        >
          <FolderPlus :size="13" aria-hidden="true" />{{ t('telegram.createTopic') }}
        </button>
      </template>
    </div>
    <p v-if="newProject" class="truncate font-mono text-2xs text-ink-faint" :title="newProject">{{ newProject }}</p>
    <p v-if="!tg.chat" class="text-2xs text-ink-muted">{{ t('telegram.pickGroupFirst') }}</p>
    <details class="group" :open="!tg.chat || undefined" data-telegram-link>
      <summary class="flex cursor-pointer list-none items-center gap-1 text-xs text-ink-muted [&::-webkit-details-marker]:hidden">
        <ChevronRight :size="13" class="transition-transform duration-(--ccm-dur-fast) group-open:rotate-90" aria-hidden="true" />{{ t('telegram.linkSection') }}
      </summary>
      <div class="mt-2 flex flex-col gap-1">
        <label for="telegram-link" class="text-xs text-ink-muted">{{ t('telegram.link') }}</label>
        <div class="flex items-center gap-2">
          <input
            id="telegram-link"
            v-model="link"
            type="text"
            spellcheck="false"
            maxlength="300"
            :placeholder="t('telegram.linkPlaceholder')"
            :aria-invalid="linkView ? !linkView.ok : undefined"
            class="ccm-field min-w-0 flex-1 font-mono text-xs"
            data-telegram-link-input
          />
          <button type="button" class="ccm-btn shrink-0" :disabled="!newProject || !parsedLink" data-telegram-add-link @click="addByLink">{{ t('telegram.addLink') }}</button>
        </div>
        <Transition name="ccm-swap" mode="out-in">
          <p v-if="linkView" :key="linkView.text" class="truncate text-2xs" :class="linkView.ok ? 'text-success' : 'text-st-error'" aria-live="polite" data-telegram-link-view>{{ linkView.text }}</p>
          <p v-else class="text-2xs text-ink-faint">{{ t('telegram.linkHint') }}</p>
        </Transition>
      </div>
    </details>
  </div>
</template>
