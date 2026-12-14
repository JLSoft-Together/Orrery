<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { ChevronRight, CircleDashed, ExternalLink, Folder, FolderPlus, GripVertical, Hash, Link2, MessageSquare, Pin, Send, ShieldAlert, Terminal, Trash2, TriangleAlert, Unlink, Users } from 'lucide-vue-next'
import type { TelegramError } from '@ccm/shared'
import { topicUrl } from '../lib/telegram'
import { useTelegramStore } from '../stores/telegram'
import { useTelegramPanel } from '../composables/useTelegramPanel'
import { useTopicMap } from '../composables/useTopicMap'
import { useTopicTree } from '../composables/useTopicTree'
import AppSelect from '../../../core/components/AppSelect.vue'
import SegmentedControl from '../../../core/components/ui/SegmentedControl.vue'
import StatusIcon from '../../../core/components/StatusIcon.vue'
import TelegramTopicAdd from './TelegramTopicAdd.vue'
import TelegramUnrouted from './TelegramUnrouted.vue'

const { t } = useI18n()
const tg = useTelegramStore()
const { testing, test, ago } = useTelegramPanel()
const {
  closedLinks, removeClosed, topicRows, scannedTopics, topicQuery, topicFilter, topicFilterOptions, topicGroups, unrouted, sessionLinks, inChat, chatTopicOptions, topicName, moveRoute,
  creating, createTopic, routeName, removeRoute, showSession, setKeep, moveSession, removeSessionLink, goneFix, applyGoneFix, openTopic,
} = useTopicMap()
const { dragging, dropOver, UNLINK, filtering, hideEmpty, isCollapsed, toggleChat, expandChat, tree, allCollapsed, collapseAll, dragLinked, onDragStart, onDragEnd, onDragOver, onDragLeave, onDrop } = useTopicTree()

const topicSentAgo = (g: { lastSentAt?: number }): string => (g.lastSentAt ? t('telegram.topicMap.sentAgo', { when: ago(g.lastSentAt) }) : '')
const topicErrorText = (g: { lastError?: TelegramError }): string => (g.lastError ? t(`telegram.topicMap.errors.${g.lastError}`) : '')
const topicFailing = (g: { lastError?: TelegramError; broken: boolean; gone: boolean }): boolean => !!g.lastError && !g.broken && !g.gone
</script>

<template>
  <div>
    <div class="mb-1.5 flex items-center gap-2 px-3">
      <h4 class="text-2xs font-semibold text-ink-muted">{{ t('telegram.topicMap.title') }}</h4>
      <button v-if="tree.length" type="button" class="ccm-btn-plain ml-auto text-2xs" :aria-pressed="hideEmpty" :class="hideEmpty ? 'text-accent-ink' : ''" data-telegram-tree-hide-empty @click="hideEmpty = !hideEmpty">
        {{ t('telegram.tree.hideEmpty') }}
      </button>
      <button v-if="tree.length > 1" type="button" class="ccm-btn-plain text-2xs" data-telegram-tree-collapse-all @click="collapseAll">
        {{ allCollapsed ? t('telegram.tree.expandAll') : t('telegram.tree.collapseAll') }}
      </button>
      <button v-if="closedLinks.length" type="button" class="ccm-btn-plain text-2xs" data-telegram-remove-closed @click="removeClosed">
        <Trash2 :size="12" aria-hidden="true" />{{ t('telegram.topicMap.removeClosed', { n: closedLinks.length }, closedLinks.length) }}
      </button>
    </div>
    <div v-if="topicRows > 3 || scannedTopics > 8" class="mb-2 flex flex-wrap items-center gap-2 px-3" data-telegram-topic-filter>
      <input v-model="topicQuery" type="search" spellcheck="false" maxlength="80" :aria-label="t('telegram.topicMap.search')" :placeholder="t('telegram.topicMap.search')" class="ccm-field min-w-0 flex-1 basis-40 text-xs" data-telegram-topic-search />
      <SegmentedControl v-model="topicFilter" :options="topicFilterOptions" :label="t('telegram.topicMap.filterLabel')" data-telegram-topic-chips />
    </div>
    <p v-if="topicGroups.length || unrouted.length || tree.length" class="mb-1.5 flex items-start gap-1.5 px-3 text-2xs leading-relaxed text-ink-faint" data-telegram-drag-hint>
      <GripVertical :size="12" class="mt-0.5 shrink-0" aria-hidden="true" />{{ t('telegram.drag.howto') }}
    </p>
    <Transition name="ccm-swap">
      <div v-if="dragging" class="sticky top-0 z-10 mb-2 flex flex-wrap items-center gap-1.5 rounded-inner border border-dashed border-accent bg-surface px-2 py-1.5 shadow-sm" data-telegram-drop-strip>
        <span class="text-2xs text-ink-faint">{{ t('telegram.tree.dropHint') }}</span>
        <span
          v-if="dragLinked"
          class="ml-auto inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-2xs transition-colors"
          :class="dropOver === UNLINK ? 'border-st-error bg-fill text-st-error' : 'border-line bg-fill text-ink-muted'"
          data-telegram-drop-unlink
          @dragover="onDragOver($event, UNLINK)"
          @dragleave="onDragLeave($event, UNLINK)"
          @drop="onDrop($event, UNLINK)"
        >
          <Unlink :size="11" aria-hidden="true" />{{ t('telegram.drag.unlink') }}
        </span>
      </div>
    </Transition>
    <div class="ccm-group overflow-hidden" data-telegram-routes>
      <p v-if="!tree.length" class="px-3 py-2 text-2xs text-ink-muted" data-telegram-routes-empty>{{ filtering ? t('telegram.topicMap.noMatch') : t('telegram.topicMap.empty') }}</p>
      <ul class="divide-y divide-line" data-telegram-tree>
        <li v-for="c in tree" :key="c.chatId" data-telegram-tree-chat>
          <button
            type="button"
            class="flex w-full min-w-0 items-center gap-2 px-3 py-2 text-left hover:bg-fill"
            :aria-expanded="filtering || !isCollapsed(c.chatId)"
            data-telegram-tree-toggle
            @click="toggleChat(c.chatId)"
            @dragover="dragging && expandChat(c.chatId)"
          >
            <ChevronRight :size="13" class="shrink-0 text-ink-faint transition-transform duration-(--ccm-dur-fast)" :class="!filtering && isCollapsed(c.chatId) ? '' : 'rotate-90'" aria-hidden="true" />
            <Users :size="13" class="shrink-0 text-ink-muted" aria-hidden="true" />
            <span class="min-w-0 truncate text-sm font-medium" :title="c.title">{{ c.title }}</span>
            <span class="shrink-0 text-2xs text-ink-faint tabular-nums">{{ t('telegram.tree.count', { linked: c.linked, total: c.total }) }}</span>
            <span v-if="c.admin === false" class="ml-auto inline-flex shrink-0 items-center gap-1 text-2xs text-warning" :title="t('telegram.notAdminHint')"><ShieldAlert :size="12" aria-hidden="true" />{{ t('telegram.notAdmin') }}</span>
          </button>
          <ul v-show="filtering || !isCollapsed(c.chatId)" class="divide-y divide-line border-t border-line">
            <li
              v-for="x in c.topics"
              :key="x.key"
              class="group/topic transition-colors"
              :class="dragging && dropOver === x.key ? 'bg-accent-soft shadow-[inset_0_0_0_1.5px_var(--color-accent)]' : ''"
              data-telegram-topic
              :data-linked="x.group ? 'true' : 'false'"
              @dragover="onDragOver($event, x.key)"
              @dragleave="onDragLeave($event, x.key)"
              @drop="onDrop($event, x)"
            >
              <div class="flex min-w-0 items-center gap-1.5 py-1.5 pr-3 pl-7">
                <Hash :size="12" class="shrink-0 text-ink-faint" aria-hidden="true" />
                <span class="min-w-0 truncate text-xs" :class="x.group ? 'font-medium text-ink' : 'text-ink-muted'" :title="x.name">{{ x.name }}</span>
                <span v-if="x.group?.gone" class="inline-flex shrink-0 items-center gap-1 rounded-full bg-fill px-1.5 py-px text-2xs text-warning" :title="t('telegram.topicMap.goneHint')" data-telegram-topic-gone>
                  <TriangleAlert :size="12" aria-hidden="true" />{{ t('telegram.topicMap.gone') }}
                </span>
                <span v-if="x.group?.broken" class="inline-flex shrink-0 items-center gap-1 rounded-full bg-fill px-1.5 py-px text-2xs text-warning" :title="t('telegram.topicMap.brokenHint')" data-telegram-topic-broken>
                  <TriangleAlert :size="12" aria-hidden="true" />{{ t('telegram.topicMap.broken') }}
                </span>
                <span v-if="x.group && topicFailing(x.group)" class="inline-flex shrink-0 items-center gap-1 rounded-full bg-fill px-1.5 py-px text-2xs text-warning" :title="t('telegram.topicMap.errorHint')" data-telegram-topic-error>
                  <TriangleAlert :size="12" aria-hidden="true" />{{ t('telegram.topicMap.lastError', { error: topicErrorText(x.group) }) }}
                </span>
                <span v-else-if="x.group && topicSentAgo(x.group) && !x.group.broken && !x.group.gone" class="inline-flex shrink-0 items-center gap-1 text-2xs text-ink-faint" data-telegram-topic-sent>
                  <Send :size="11" aria-hidden="true" />{{ topicSentAgo(x.group) }}
                </span>
                <span v-if="x.group?.projects.length && x.group.sessions.length" class="ml-auto shrink-0 text-2xs text-ink-faint">{{ t('telegram.topicMap.sessionFirst') }}</span>
                <span v-if="!x.group" class="ml-auto shrink-0 text-2xs text-ink-faint opacity-0 transition-opacity group-hover/topic:opacity-100" :class="dragging ? 'opacity-100' : ''">{{ t('telegram.tree.dropHere') }}</span>
                <button
                  v-if="topicUrl(x.chatId, x.threadId) && !x.group?.gone"
                  type="button"
                  class="ccm-btn-plain shrink-0 px-1 opacity-0 transition-opacity group-hover/topic:opacity-100 focus-visible:opacity-100"
                  :class="x.group && !(x.group.projects.length && x.group.sessions.length) ? 'ml-auto' : ''"
                  :aria-label="t('telegram.topicMap.open', { topic: x.name })"
                  :title="t('telegram.topicMap.open', { topic: x.name })"
                  data-telegram-topic-open
                  @click="openTopic(x)"
                >
                  <ExternalLink :size="12" aria-hidden="true" />
                </button>
              </div>
              <div v-if="x.group?.gone" class="flex flex-wrap items-center gap-x-2 pr-3 pb-1 pl-12 text-2xs leading-relaxed text-ink-muted" data-telegram-topic-gone-hint>
                <span class="min-w-0 flex-1 basis-60">{{ t('telegram.topicMap.goneHint') }}</span>
                <button v-if="goneFix(x.group)" type="button" class="ccm-btn text-2xs" data-telegram-topic-gone-fix @click="applyGoneFix(x.group)">
                  <Link2 :size="12" aria-hidden="true" />{{ t('telegram.topicMap.goneFix', { topic: goneFix(x.group)!.topic.name }) }}
                </button>
              </div>
              <div v-if="x.group?.broken" class="flex flex-wrap items-center gap-x-2 pr-3 pb-1 pl-12 text-2xs leading-relaxed text-ink-muted" data-telegram-topic-fix>
                <span class="min-w-0 flex-1 basis-60">{{ t('telegram.topicMap.brokenHint') }}</span>
                <button
                  type="button"
                  class="ccm-btn-plain text-2xs"
                  :disabled="testing !== null"
                  data-telegram-topic-retest
                  @click="x.group.sessions[0] ? test(x.group.sessions[0].project, x.group.sessions[0].session) : test(x.group.projects[0]?.project)"
                >
                  <Send :size="12" aria-hidden="true" />{{ t('telegram.topicMap.retest') }}
                </button>
              </div>
              <div v-if="x.group && topicFailing(x.group)" class="flex flex-wrap items-center gap-x-2 pr-3 pb-1 pl-12 text-2xs leading-relaxed text-ink-muted" data-telegram-topic-error-fix>
                <span class="min-w-0 flex-1 basis-60">{{ t('telegram.topicMap.errorHint') }}</span>
                <button
                  type="button"
                  class="ccm-btn-plain text-2xs"
                  :disabled="testing !== null"
                  data-telegram-topic-retest
                  @click="x.group.sessions[0] ? test(x.group.sessions[0].project, x.group.sessions[0].session) : test(x.group.projects[0]?.project)"
                >
                  <Send :size="12" aria-hidden="true" />{{ t('telegram.topicMap.retest') }}
                </button>
              </div>
              <ul v-if="x.group">
                <li
                  v-for="r in x.group.projects"
                  :key="`p:${r.project}`"
                  draggable="true"
                  class="group/row relative flex w-full cursor-grab flex-wrap items-center gap-x-2 gap-y-1 py-1.5 pr-3 pl-12 active:cursor-grabbing"
                  :class="dragging?.kind === 'project' && dragging.project === r.project ? 'opacity-50' : ''"
                  :title="t('telegram.drag.rowHint')"
                  data-telegram-route
                  @dragstart="onDragStart($event, { kind: 'project', project: r.project, name: routeName(r) })"
                  @dragend="onDragEnd"
                >
                  <GripVertical :size="12" class="absolute top-1/2 left-7 -translate-y-1/2 text-ink-faint opacity-60 transition-opacity group-hover/row:opacity-100" aria-hidden="true" />
                  <Folder :size="13" class="shrink-0 text-ink-faint" :aria-label="t('telegram.project')" />
                  <div class="min-w-0 flex-1 basis-40">
                    <p class="truncate text-sm" :title="r.project">{{ routeName(r) }}</p>
                    <p class="truncate font-mono text-2xs text-ink-faint" :title="r.project">{{ r.project }}</p>
                  </div>
                  <AppSelect
                    v-if="inChat(r)"
                    :model-value="r.threadId"
                    :options="chatTopicOptions"
                    :label="t('telegram.topic')"
                    :display="topicName(r)"
                    size="sm"
                    data-telegram-route-topic
                    @update:model-value="(v: number | null) => moveRoute(r, v)"
                  />
                  <button
                    v-if="tg.chat?.canManageTopics"
                    type="button"
                    class="ccm-btn-plain px-1.5 opacity-0 transition-opacity group-hover/row:opacity-100 group-focus-within/row:opacity-100"
                    :disabled="creating !== null"
                    :aria-label="t('telegram.createTopicTitle')"
                    :title="t('telegram.createTopicTitle')"
                    data-telegram-route-create
                    @click="createTopic(r.project)"
                  >
                    <FolderPlus :size="13" aria-hidden="true" />
                  </button>
                  <button type="button" class="ccm-btn-plain px-1.5 opacity-0 transition-opacity group-hover/row:opacity-100 group-focus-within/row:opacity-100" :disabled="testing !== null" :aria-label="t('telegram.testRow')" :title="t('telegram.testRow')" data-telegram-route-test @click="test(r.project)">
                    <Send :size="13" :class="testing === r.project ? 'ccm-pulse' : ''" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    class="ccm-btn-plain px-1.5 opacity-0 transition-opacity group-hover/row:opacity-100 group-focus-within/row:opacity-100 text-st-error"
                    :aria-label="t('telegram.removeTitle', { name: routeName(r) })"
                    :title="t('telegram.removeTitle', { name: routeName(r) })"
                    data-telegram-route-remove
                    @click="removeRoute(r.project)"
                  >
                    <Trash2 :size="13" aria-hidden="true" />
                  </button>
                </li>
                <li
                  v-for="r in x.group.sessions"
                  :key="`s:${r.session}`"
                  draggable="true"
                  class="group/row relative flex w-full cursor-grab flex-wrap items-center gap-x-2 gap-y-1 py-1.5 pr-3 pl-12 active:cursor-grabbing"
                  :class="dragging?.kind === 'session' && dragging.route.session === r.session ? 'opacity-50' : ''"
                  :title="t('telegram.drag.rowHint')"
                  data-telegram-session-link
                  @dragstart="onDragStart($event, { kind: 'session', route: r })"
                  @dragend="onDragEnd"
                >
                  <GripVertical :size="12" class="absolute top-1/2 left-7 -translate-y-1/2 text-ink-faint opacity-60 transition-opacity group-hover/row:opacity-100" aria-hidden="true" />
                  <MessageSquare :size="13" class="shrink-0 text-ink-faint" :aria-label="t('telegram.connect.session')" />
                  <div class="min-w-0 flex-1 basis-40">
                    <button v-if="r.pane" type="button" class="block max-w-full truncate text-left text-sm hover:underline" :title="t('telegram.sessionLinks.show', { name: r.name })" data-telegram-session-link-name @click="showSession(r.pane)">{{ r.name }}</button>
                    <p v-else class="truncate text-sm text-ink-muted" :title="r.name">{{ r.name }}</p>
                    <p class="truncate font-mono text-2xs text-ink-faint" :title="r.project">{{ r.project }}</p>
                  </div>
                  <span
                    class="inline-flex max-w-40 items-center gap-1 rounded-full bg-fill px-1.5 py-px text-2xs"
                    :class="r.live ? 'text-ink' : 'text-ink-muted'"
                    :title="r.live ? r.live.word : t('telegram.sessionLinks.closedHint')"
                    :data-state="r.live?.state ?? 'closed'"
                    data-telegram-session-link-state
                  >
                    <StatusIcon v-if="r.live" :status="r.live.badge" :size="12" /><CircleDashed v-else :size="12" class="shrink-0" aria-hidden="true" /><span class="truncate">{{ r.live ? r.live.word : t('telegram.sessionLinks.closed') }}</span>
                  </span>
                  <AppSelect
                    v-if="inChat(r)"
                    :model-value="r.threadId"
                    :options="chatTopicOptions"
                    :label="t('telegram.topic')"
                    :display="topicName(r)"
                    size="sm"
                    data-telegram-session-link-topic
                    @update:model-value="(v: number | null) => moveSession(r, v)"
                  />
                  <button
                    type="button"
                    class="ccm-btn-plain px-1.5"
                    :class="r.keep ? 'text-accent-ink' : 'opacity-0 transition-opacity group-hover/row:opacity-100 group-focus-within/row:opacity-100'"
                    :aria-pressed="!!r.keep"
                    :aria-label="t('telegram.sessionLinks.keep')"
                    :title="t(r.keep ? 'telegram.sessionLinks.keepOn' : 'telegram.sessionLinks.keepOff')"
                    data-telegram-session-link-keep
                    @click="setKeep(r)"
                  >
                    <Pin :size="13" aria-hidden="true" />
                  </button>
                  <button type="button" class="ccm-btn-plain px-1.5 opacity-0 transition-opacity group-hover/row:opacity-100 group-focus-within/row:opacity-100" :disabled="testing !== null" :aria-label="t('telegram.testRow')" :title="t('telegram.testRow')" data-telegram-session-link-test @click="test(r.project, r.session)">
                    <Send :size="13" :class="testing === r.session ? 'ccm-pulse' : ''" aria-hidden="true" />
                  </button>
                  <button
                    v-if="r.pane"
                    type="button"
                    class="ccm-btn-plain px-1.5 opacity-0 transition-opacity group-hover/row:opacity-100 group-focus-within/row:opacity-100"
                    :aria-label="t('telegram.sessionLinks.show', { name: r.name })"
                    :title="t('telegram.sessionLinks.show', { name: r.name })"
                    data-telegram-session-link-show
                    @click="showSession(r.pane)"
                  >
                    <Terminal :size="13" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    class="ccm-btn-plain px-1.5 opacity-0 transition-opacity group-hover/row:opacity-100 group-focus-within/row:opacity-100 text-st-error"
                    :aria-label="t('telegram.sessionLinks.remove', { name: r.name })"
                    :title="t('telegram.sessionLinks.remove', { name: r.name })"
                    data-telegram-session-link-remove
                    @click="removeSessionLink(r.session)"
                  >
                    <Trash2 :size="13" aria-hidden="true" />
                  </button>
                </li>
              </ul>
            </li>
          </ul>
        </li>
      </ul>
      <p v-if="sessionLinks.length" class="border-t border-line px-3 py-1.5 text-2xs text-ink-faint">{{ t('telegram.sessionLinks.hint') }}</p>
      <TelegramTopicAdd />
    </div>
    <TelegramUnrouted />
  </div>
</template>
