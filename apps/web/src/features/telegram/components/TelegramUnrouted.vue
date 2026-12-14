<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Folder, FolderPlus, GripVertical, Link2, RefreshCw } from 'lucide-vue-next'
import { pinLeaving } from '../../../core/lib/motion'
import { projectLabel } from '../lib/telegram'
import { useTelegramStore } from '../stores/telegram'
import { useTopicMap } from '../composables/useTopicMap'
import { useTopicTree } from '../composables/useTopicTree'
import AppSelect from '../../../core/components/AppSelect.vue'
import StatusIcon from '../../../core/components/StatusIcon.vue'

const { t } = useI18n()
const tg = useTelegramStore()
const { unrouted, bulkSuggest, bulkBusy, routeAllSuggested, showSession, routeProject, pickTopicOptions, GENERAL, creating, createTopic, scan } = useTopicMap()
const { dragging, onDragStart, onDragEnd } = useTopicTree()
</script>

<template>
  <template v-if="unrouted.length">
    <div class="mt-4 mb-1.5 flex items-center gap-2 px-3">
      <h4 class="text-2xs font-semibold text-ink-muted">{{ t('telegram.unrouted.title') }}, {{ unrouted.length }}</h4>
      <button v-if="bulkSuggest.length > 1" type="button" class="ccm-btn-plain ml-auto text-2xs" :disabled="bulkBusy" :title="t('telegram.unrouted.allHint')" data-telegram-unrouted-all @click="routeAllSuggested">
        <Link2 :size="12" aria-hidden="true" />{{ t('telegram.unrouted.all', { n: bulkSuggest.length }) }}
      </button>
    </div>
    <div class="ccm-group overflow-hidden" data-telegram-unrouted>
      <TransitionGroup tag="ul" name="ccm-list" class="relative divide-y divide-line" @before-leave="pinLeaving">
        <li
          v-for="u in unrouted"
          :key="u.project"
          :draggable="!!tg.chat"
          class="group/row relative flex flex-wrap items-center gap-x-2 gap-y-1 py-1.5 pr-3 pl-7"
          :class="[tg.chat ? 'cursor-grab active:cursor-grabbing' : '', dragging?.kind === 'project' && dragging.project === u.project ? 'opacity-50' : '']"
          :title="tg.chat ? t('telegram.drag.rowHint') : undefined"
          data-telegram-unrouted-row
          @dragstart="onDragStart($event, { kind: 'project', project: u.project, name: projectLabel(u.project) })"
          @dragend="onDragEnd"
        >
          <GripVertical :size="12" class="absolute top-1/2 left-2 -translate-y-1/2 text-ink-faint opacity-60 transition-opacity group-hover/row:opacity-100" aria-hidden="true" />
          <Folder :size="13" class="shrink-0 text-ink-faint" aria-hidden="true" />
          <div class="min-w-0 flex-1 basis-40">
            <p class="truncate text-sm" :title="u.project">{{ projectLabel(u.project) }}</p>
            <p class="flex min-w-0 flex-wrap items-center gap-x-2 text-2xs text-ink-faint">
              <button
                v-for="x in u.sessions"
                :key="x.key"
                type="button"
                class="inline-flex max-w-48 items-center gap-1 hover:underline"
                :title="`${x.name}, ${x.live.word}`"
                @click="showSession(x.key)"
              >
                <StatusIcon :status="x.live.badge" :size="11" /><span class="truncate">{{ x.name }}</span>
              </button>
            </p>
          </div>
          <template v-if="tg.chat">
            <button v-if="u.suggest" type="button" class="ccm-btn text-xs" :title="t('telegram.unrouted.suggestHint')" data-telegram-unrouted-suggest @click="routeProject(u.project, u.suggest.threadId)">
              <Link2 :size="12" aria-hidden="true" />{{ t('telegram.unrouted.suggest', { topic: u.suggest.name }) }}
            </button>
            <AppSelect
              :model-value="''"
              :options="pickTopicOptions"
              :label="t('telegram.topic')"
              :display="u.suggest ? t('telegram.unrouted.other') : t('telegram.unrouted.pick')"
              size="sm"
              data-telegram-unrouted-topic
              @update:model-value="(v: string) => v && routeProject(u.project, v === GENERAL ? null : Number(v))"
            />
            <button
              v-if="!u.suggest && tg.chat.canManageTopics"
              type="button"
              class="ccm-btn-plain px-1.5"
              :disabled="creating !== null"
              :aria-label="t('telegram.createTopicTitle')"
              :title="t('telegram.createTopicTitle')"
              data-telegram-unrouted-create
              @click="createTopic(u.project)"
            >
              <FolderPlus :size="13" :class="creating === u.project ? 'ccm-pulse' : ''" aria-hidden="true" />
            </button>
          </template>
        </li>
      </TransitionGroup>
      <p class="flex flex-wrap items-center gap-2 border-t border-line px-3 py-1.5 text-2xs text-ink-faint">
        {{ tg.chat ? t('telegram.unrouted.hint') : t('telegram.unrouted.scanFirst') }}
        <button v-if="!tg.chat" type="button" class="ccm-btn-plain text-2xs" :disabled="!tg.state?.configured || tg.scanning" data-telegram-unrouted-scan @click="scan">
          <RefreshCw :size="12" :class="tg.scanning ? 'ccm-spin' : ''" aria-hidden="true" />{{ tg.scanning ? t('telegram.scanning') : t('telegram.scan') }}
        </button>
      </p>
    </div>
  </template>
</template>
