<script setup lang="ts">
import { Check, CircleAlert, Copy, LoaderCircle, Minus, RefreshCw, TriangleAlert } from 'lucide-vue-next'
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import PageBar from '../components/PageBar.vue'
import { buildDiagnostics, type CheckRow, type Msg, type RowState } from '../lib/statusModel'
import { initialRows, runChecks, sharedProbeMemo, type ProbeDeps } from '../lib/statusProbe'
import { shortId } from '../lib/statusModel'
import { connectWebSocket } from '../remote/wire'
import { DEFAULT_CONFIG } from '../remote/types'
import { useHubStore } from '../stores/hub'
import { useUpdateStore } from '../stores/update'

const { t } = useI18n()
const hub = useHubStore()
const update = useUpdateStore()

const rows = ref<CheckRow[]>([])
const running = ref(false)
const copied = ref(false)
let session = 0
let controller: AbortController | null = null

const icons: Record<RowState, typeof Check> = { run: LoaderCircle, ok: Check, warn: TriangleAlert, fail: CircleAlert, skip: Minus }

function text(msg: Msg | undefined): string {
  return msg ? t(msg.key, msg.args ?? {}) : ''
}

function deps(signal: AbortSignal): ProbeDeps {
  return {
    online: () => navigator.onLine,
    fetcher: (input, init) => fetch(input, init),
    connector: connectWebSocket,
    nowMs: () => Date.now(),
    versionUrl: `${import.meta.env.BASE_URL}version.json`,
    ownProto: DEFAULT_CONFIG.proto,
    origin: location.origin,
    httpBudgetMs: 6000,
    relayBudgetMs: DEFAULT_CONFIG.relayConnectTimeoutMs,
    lanBudgetMs: DEFAULT_CONFIG.lanBudgetMs,
    settleMs: 900,
    lanPort: DEFAULT_CONFIG.lanPort,
    signal,
    memo: sharedProbeMemo,
  }
}

async function run(): Promise<void> {
  const mine = ++session
  controller?.abort()
  controller = new AbortController()
  const signal = controller.signal
  const inputs = hub.machines.map((machine) => ({ machine, link: hub.linkOf(machine.id), rtt: hub.rtt[machine.id] }))
  rows.value = initialRows(inputs, location.origin)
  running.value = true
  await runChecks(deps(signal), inputs, { state: update.state, waiting: update.workerWaiting }, (row) => {
    if (mine !== session) return
    rows.value = rows.value.map((r) => (r.id === row.id ? row : r))
  })
  if (mine === session) running.value = false
}

const summary = computed(() => {
  if (running.value) return 'run'
  if (rows.value.some((r) => r.state === 'fail')) return 'fail'
  if (rows.value.some((r) => r.state === 'warn')) return 'warn'
  return 'ok'
})

async function copy(): Promise<void> {
  const secrets = hub.machines.flatMap((m) => [m.relayToken ?? '', m.id])
  const shorten = (value: string) => hub.machines.reduce((acc, m) => acc.split(m.id).join(shortId(m.id)), value)
  const report = buildDiagnostics({
    at: Date.now(),
    web: update.info?.web ?? null,
    proto: DEFAULT_CONFIG.proto,
    online: navigator.onLine,
    userAgent: navigator.userAgent,
    rows: rows.value.map((r) => ({ state: r.state, label: shorten(text(r.label)), detail: shorten(text(r.detail)), hint: shorten(text(r.hint)) })),
    secrets: secrets.filter(Boolean),
  })
  try {
    await navigator.clipboard.writeText(report)
    copied.value = true
    setTimeout(() => (copied.value = false), 2000)
  } catch {
    copied.value = false
  }
}

onMounted(() => void run())

onBeforeUnmount(() => {
  session++
  controller?.abort()
  controller = null
})
</script>

<template>
  <section class="page" data-testid="status-view">
    <PageBar :title="t('conn.title')">
      <template #right>
        <button type="button" class="icon-btn" :disabled="running" :aria-label="t('conn.rerun')" data-testid="status-rerun" @click="run()">
          <RefreshCw :size="20" :stroke-width="2" aria-hidden="true" />
        </button>
      </template>
    </PageBar>

    <p class="summary" :class="`s-${summary}`" role="status" data-testid="status-summary">{{ t(`conn.summary.${summary}`) }}</p>

    <ul class="card list" data-testid="status-rows">
      <li v-for="row in rows" :key="row.id" class="row" :class="`s-${row.state}`" :data-testid="`status-${row.id}`" :data-state="row.state">
        <component :is="icons[row.state]" :size="20" :stroke-width="2.2" class="ico" :class="{ spin: row.state === 'run' }" aria-hidden="true" />
        <div class="body">
          <span class="label">{{ text(row.label) }}</span>
          <span v-if="row.detail" class="detail">{{ text(row.detail) }}</span>
          <span v-if="row.hint && (row.state === 'warn' || row.state === 'fail')" class="hint">{{ text(row.hint) }}</span>
        </div>
      </li>
    </ul>

    <button type="button" class="btn" :disabled="running" data-testid="status-copy" @click="copy()">
      <Copy :size="18" :stroke-width="2" aria-hidden="true" />
      {{ copied ? t('conn.copied') : t('conn.copy') }}
    </button>
    <p class="note">{{ t('conn.privacy') }}</p>
  </section>
</template>

<style scoped>
.page {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 0 16px 24px;
}

.icon-btn {
  display: grid;
  place-items: center;
  width: 44px;
  height: 44px;
  border: 0;
  background: transparent;
  color: var(--ccm-ink);
}

.icon-btn:disabled {
  opacity: 0.4;
}

.summary {
  margin: 8px 0 0 4px;
  font-size: 1.125rem;
  font-weight: 700;
}

.summary.s-ok {
  color: var(--ccm-done);
}

.summary.s-warn {
  color: var(--ccm-warning);
}

.summary.s-fail {
  color: var(--ccm-error);
}

.summary.s-run {
  color: var(--ccm-ink-muted);
}

.list {
  display: flex;
  flex-direction: column;
  margin: 0;
  padding: 0 14px;
  list-style: none;
}

.row {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  padding: 12px 0;
  border-bottom: 1px solid var(--ccm-line);
}

.row:last-child {
  border-bottom: 0;
}

.ico {
  flex: none;
  margin-top: 1px;
}

.s-ok .ico {
  color: var(--ccm-done);
}

.s-warn .ico {
  color: var(--ccm-warning);
}

.s-fail .ico {
  color: var(--ccm-error);
}

.s-run .ico,
.s-skip .ico {
  color: var(--ccm-idle);
}

.body {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.label {
  font-weight: 600;
  overflow-wrap: anywhere;
}

.detail {
  font-size: 0.875rem;
  color: var(--ccm-ink-muted);
  overflow-wrap: anywhere;
}

.hint {
  margin-top: 2px;
  font-size: 0.875rem;
  color: var(--ccm-ink);
  overflow-wrap: anywhere;
}

.note {
  margin: 0 4px;
  font-size: 0.8125rem;
  color: var(--ccm-ink-muted);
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
