<script setup lang="ts">
import { CircleStop, LoaderCircle, Pencil, TriangleAlert } from 'lucide-vue-next'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { FeedState } from '../lib/chatFeed'
import { chatView, fileTotals, splitPath } from '../lib/chatModel'
import ChatMarkdown from './ChatMarkdown.vue'
import ChatTools from './ChatTools.vue'

const props = defineProps<{ state: FeedState | null }>()
const emit = defineEmits<{ older: []; retry: [] }>()
const { t } = useI18n()
const items = computed(() => (props.state ? chatView(props.state.log) : []))
const loading = computed(() => !props.state || (props.state.status === 'loading' && items.value.length === 0))
const failed = computed(() => props.state?.status === 'error' || props.state?.status === 'unsupported')
const canOlder = computed(() => props.state !== null && props.state.log.older !== null)
</script>

<template>
  <div class="msgs" data-testid="guest-chat">
    <p v-if="loading" class="center"><LoaderCircle class="spin" :size="18" :stroke-width="2.2" aria-hidden="true" />{{ t('common.loading') }}</p>
    <div v-else-if="failed" class="center" role="alert">
      <span class="bad"><TriangleAlert :size="16" :stroke-width="2.2" aria-hidden="true" /> {{ t('guest.chatFailed') }}</span>
      <button type="button" class="mini" @click="emit('retry')">{{ t('common.retry') }}</button>
    </div>
    <p v-else-if="items.length === 0" class="center">{{ t('guest.chatEmpty') }}</p>
    <template v-else>
      <button v-if="canOlder" type="button" class="mini older" :disabled="state?.older" @click="emit('older')">{{ t('guest.older') }}</button>
      <template v-for="item in items" :key="item.id">
        <div v-if="item.k === 'me'" class="me" data-testid="guest-me"><div class="bub">{{ item.text }}</div></div>
        <div v-else-if="item.k === 'ai'" class="ai" data-testid="guest-ai"><ChatMarkdown :text="item.text" no-copy /></div>
        <ChatTools v-else-if="item.k === 'tools'" :item="item" />
        <div v-else-if="item.k === 'files'" class="files" data-testid="guest-files">
          <p class="files-head"><Pencil :size="16" :stroke-width="2" aria-hidden="true" />{{ t('chat.files', { n: item.files.length + (item.more ?? 0) }, item.files.length + (item.more ?? 0)) }}<span class="add">+{{ fileTotals(item.files).add }}</span><span v-if="fileTotals(item.files).del" class="del">-{{ fileTotals(item.files).del }}</span></p>
          <p v-for="f in item.files" :key="f.path" class="f-row"><span class="dir">{{ splitPath(f.path).dir }}</span>{{ splitPath(f.path).name }}</p>
        </div>
        <p v-else-if="item.k === 'sys'" class="sys" :class="item.kind">
          <CircleStop v-if="item.kind === 'stop'" :size="14" :stroke-width="2.2" aria-hidden="true" />
          <TriangleAlert v-else-if="item.kind !== 'compact'" :size="14" :stroke-width="2.2" aria-hidden="true" />
          {{ item.text || t(`chat.sys.${item.kind}`) }}
        </p>
      </template>
    </template>
  </div>
</template>

<style scoped>
.msgs {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: 20px;
  padding: 12px 20px 28px;
  overflow-x: hidden;
  overflow-y: auto;
  overscroll-behavior: contain;
}

.msgs > * {
  flex: none;
}

.center {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  margin: auto;
  font-size: 0.9rem;
  color: var(--ccm-ink-muted);
}

.bad {
  color: var(--ccm-error);
  font-weight: 600;
}

.mini {
  align-self: center;
  min-height: 44px;
  padding: 0 14px;
  border: 0;
  border-radius: 22px;
  background: transparent;
  color: var(--ccm-ink);
  font-size: 0.84rem;
  font-weight: 700;
}

.mini:disabled {
  color: var(--ccm-ink-faint);
}

.me {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
}

.bub {
  max-width: 82%;
  padding: 10px 16px;
  border-radius: 22px;
  background: var(--ccm-fill-strong);
  font-size: 1rem;
  line-height: 1.5;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}

.ai {
  font-size: 1.03rem;
  line-height: 1.7;
  color: var(--ccm-ink);
  overflow-wrap: anywhere;
}

.files {
  padding: 10px 14px;
  border-radius: 18px;
  background: var(--ccm-raised);
  box-shadow: inset 0 0 0 1px var(--ccm-line);
  font-size: 0.875rem;
}

.files p {
  margin: 0;
}

.files-head {
  display: flex;
  align-items: center;
  gap: 8px;
  font-weight: 600;
}

.f-row {
  padding-top: 6px;
  font-family: var(--font-mono);
  font-size: 0.8rem;
  overflow-wrap: anywhere;
}

.dir {
  color: var(--ccm-ink-muted);
}

.add {
  color: var(--ccm-done);
}

.del {
  color: var(--ccm-error);
}

.sys {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  margin: 0;
  font-size: 0.8125rem;
  color: var(--ccm-ink-muted);
}

.sys.stop svg,
.sys.error svg,
.sys.limit svg {
  color: var(--ccm-error);
}

.spin {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}
</style>
