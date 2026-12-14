<script setup lang="ts">
import { ChevronLeft, ChevronRight, Eye, Hourglass, LoaderCircle, MonitorOff, PlugZap, ShieldAlert, TimerOff, TriangleAlert } from 'lucide-vue-next'
import { computed, onBeforeUnmount, ref, shallowRef, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import AgentGlyph from '../components/AgentGlyph.vue'
import GuestChat from '../components/GuestChat.vue'
import StatusChip from '../components/StatusChip.vue'
import type { ChatFeed, FeedState } from '../lib/chatFeed'
import { formatTimeLeft, timeLeftSeconds } from '../lib/guestLink'
import { findRow, guestGroups, paneCount } from '../lib/guestModel'
import { guest, startGuest, unwatchPane, watchPane } from '../remote/guestSession'

const { t } = useI18n()
startGuest()

const groups = computed(() => guestGroups(guest.snapshot))
const total = computed(() => paneCount(groups.value))
const left = computed(() => timeLeftSeconds(guest.exp, guest.nowMs))
const leftText = computed(() => formatTimeLeft(left.value))
const soon = computed(() => left.value > 0 && left.value <= 300)

const openKey = ref<string | null>(null)
const feedState = shallowRef<FeedState | null>(null)
let feed: ChatFeed | null = null
const openRow = computed(() => (openKey.value ? findRow(groups.value, openKey.value) : null))

const endIcon = computed(() => {
  switch (guest.reason) {
    case 'expired':
      return TimerOff
    case 'offline':
      return MonitorOff
    case 'invalid':
      return ShieldAlert
    case 'rate':
      return Hourglass
    case 'lost':
      return PlugZap
    default:
      return TriangleAlert
  }
})

function open(key: string): void {
  openKey.value = key
  feedState.value = null
  feed = watchPane(key, (state) => {
    feedState.value = state
  })
}

function close(): void {
  if (openKey.value) unwatchPane(openKey.value)
  feed = null
  openKey.value = null
  feedState.value = null
}

function retry(): void {
  if (openKey.value) open(openKey.value)
}

watch(
  () => guest.snapshot,
  () => {
    if (openKey.value && !openRow.value && guest.phase === 'ready') close()
  },
)

onBeforeUnmount(close)
</script>

<template>
  <div class="guest" data-testid="guest-view">
    <header class="top">
      <button v-if="openRow && guest.phase === 'ready'" type="button" class="back" :aria-label="t('common.back')" data-testid="guest-back" @click="close()">
        <ChevronLeft :size="24" :stroke-width="2" aria-hidden="true" />
      </button>
      <div class="heading">
        <h1 class="title" data-testid="guest-title">{{ openRow && guest.phase === 'ready' ? openRow.title || t('guest.untitled') : guest.name || t('guest.title') }}</h1>
        <p v-if="openRow && guest.phase === 'ready'" class="sub">{{ guest.name }}</p>
      </div>
      <div class="meta">
        <span class="view-only" data-testid="guest-viewonly"><Eye :size="14" :stroke-width="2.2" aria-hidden="true" />{{ t('guest.viewOnly') }}</span>
        <span v-if="guest.phase === 'ready'" class="left" :class="{ soon }" data-testid="guest-left" :aria-label="t('guest.timeLeft', { time: leftText })">{{ leftText }}</span>
      </div>
    </header>

    <main class="body">
      <div v-if="guest.phase === 'connecting'" class="state" role="status" data-testid="guest-connecting">
        <LoaderCircle class="spin" :size="28" :stroke-width="2.2" aria-hidden="true" />
        <p>{{ t('guest.connecting') }}</p>
      </div>

      <div v-else-if="guest.phase === 'ended'" class="state" :class="`r-${guest.reason}`" role="alert" data-testid="guest-ended" :data-reason="guest.reason">
        <component :is="endIcon" :size="32" :stroke-width="2" aria-hidden="true" />
        <h2>{{ t(`guest.end.${guest.reason}.title`) }}</h2>
        <p>{{ t(`guest.end.${guest.reason}.body`) }}</p>
      </div>

      <GuestChat v-else-if="openRow" :state="feedState" @older="feed?.loadOlder()" @retry="retry()" />

      <p v-else-if="total === 0" class="state quiet" data-testid="guest-empty">{{ t('guest.empty') }}</p>

      <div v-else class="list">
        <section v-for="group in groups" :key="group.key" class="group" data-testid="guest-group">
          <h2 class="gname">{{ group.name || t('guest.untitled') }}</h2>
          <button v-for="row in group.rows" :key="row.key" type="button" class="row" :disabled="!row.chat" :data-testid="`guest-pane-${row.key}`" @click="open(row.key)">
            <AgentGlyph :provider="row.provider" :size="20" avatar />
            <span class="info">
              <span class="rtitle">{{ row.title || t('guest.untitled') }}</span>
              <span v-if="row.waitText" class="wait">{{ row.waitText }}</span>
              <span v-if="row.subagents > 0" class="sa">{{ t('guest.subagents', { n: row.subagents }, row.subagents) }}</span>
            </span>
            <StatusChip :rail="row.rail" />
            <ChevronRight v-if="row.chat" class="chev" :size="18" :stroke-width="2.2" aria-hidden="true" />
          </button>
        </section>
      </div>
    </main>
  </div>
</template>

<style scoped>
.guest {
  display: flex;
  flex-direction: column;
  height: 100%;
  padding-top: env(safe-area-inset-top);
  padding-left: env(safe-area-inset-left);
  padding-right: env(safe-area-inset-right);
  color: var(--ccm-ink);
}

.top {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: none;
  min-height: 56px;
  padding: 6px 12px 6px 16px;
  background: var(--ccm-material);
  border-bottom: 1px solid var(--ccm-line);
}

.back {
  display: grid;
  place-items: center;
  flex: none;
  width: 44px;
  height: 44px;
  margin-left: -10px;
  border: 0;
  background: transparent;
  color: var(--ccm-ink);
}

.heading {
  flex: 1;
  min-width: 0;
}

.title {
  margin: 0;
  overflow: hidden;
  font-size: 1.05rem;
  font-weight: 700;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.sub {
  margin: 0;
  overflow: hidden;
  font-size: 0.8125rem;
  color: var(--ccm-ink-muted);
  white-space: nowrap;
  text-overflow: ellipsis;
}

.meta {
  display: flex;
  flex: none;
  flex-direction: column;
  align-items: flex-end;
  gap: 2px;
}

.view-only {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 3px 10px;
  border: 1px solid var(--ccm-line-strong);
  border-radius: var(--radius-chip);
  color: var(--ccm-ink-muted);
  font-size: 0.78rem;
  font-weight: 600;
  white-space: nowrap;
}

.left {
  color: var(--ccm-ink-muted);
  font-size: 0.78rem;
  font-variant-numeric: tabular-nums;
}

.left.soon {
  color: var(--ccm-warning);
  font-weight: 700;
}

.body {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow-x: hidden;
  overflow-y: auto;
}

.state {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  margin: auto;
  padding: 32px 24px;
  max-width: 420px;
  text-align: center;
  color: var(--ccm-ink-muted);
}

.state h2 {
  margin: 0;
  font-size: 1.15rem;
  color: var(--ccm-ink);
}

.state p {
  margin: 0;
  line-height: 1.5;
}

.state.quiet {
  margin: auto;
}

.r-invalid svg,
.r-ended svg,
.r-expired svg,
.r-offline svg,
.r-rate svg,
.r-lost svg {
  color: var(--ccm-warning);
}

.spin {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

.list {
  display: flex;
  flex-direction: column;
  gap: 18px;
  padding: 16px 16px calc(24px + env(safe-area-inset-bottom));
}

.gname {
  margin: 0 0 8px 4px;
  font-size: 0.8125rem;
  font-weight: 700;
  letter-spacing: 0.02em;
  color: var(--ccm-ink-muted);
}

.row {
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
  min-height: 64px;
  margin-bottom: 8px;
  padding: 10px 12px;
  border: 0;
  border-radius: 18px;
  background: var(--ccm-raised);
  box-shadow: inset 0 0 0 1px var(--ccm-line);
  color: var(--ccm-ink);
  text-align: left;
}

.row:disabled {
  opacity: 1;
}

.info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.rtitle {
  overflow: hidden;
  font-weight: 650;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.wait,
.sa {
  overflow: hidden;
  font-size: 0.8125rem;
  color: var(--ccm-ink-muted);
  white-space: nowrap;
  text-overflow: ellipsis;
}

.chev {
  flex: none;
  color: var(--ccm-ink-faint);
}
</style>
