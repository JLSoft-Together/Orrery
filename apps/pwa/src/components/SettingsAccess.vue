<script setup lang="ts">
import { Ban, CircleAlert, CircleCheck, CircleSlash, History, LoaderCircle, LogOut } from 'lucide-vue-next'
import { ref, type Component } from 'vue'
import { useI18n } from 'vue-i18n'
import { accessRows, type AccessResult, type AccessRow } from '../lib/accessLog'
import { useHubStore } from '../stores/hub'

const { t, te, locale } = useI18n()
const hub = useHubStore()
const open = ref<string | null>(null)
const busy = ref(false)
const rows = ref<AccessRow[]>([])
const failed = ref(false)

const RESULT: Record<AccessResult, { icon: Component; tone: string }> = {
  ok: { icon: CircleCheck, tone: 'ok' },
  fail: { icon: CircleAlert, tone: 'warn' },
  blocked: { icon: Ban, tone: 'warn' },
  denied: { icon: CircleSlash, tone: 'muted' },
  closed: { icon: LogOut, tone: 'muted' },
}

const time = (sec: number): string => new Date(sec * 1000).toLocaleString(locale.value, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' })
const whyText = (why: string): string => (te(`access.why.${why}`) ? t(`access.why.${why}`) : why)

async function show(id: string): Promise<void> {
  if (open.value === id) {
    open.value = null
    return
  }
  open.value = id
  rows.value = []
  failed.value = false
  busy.value = true
  try {
    rows.value = accessRows(await hub.command(id, 'access.mine', undefined, 8000))
  } catch {
    failed.value = true
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="card list" data-testid="settings-access">
    <p class="hint">{{ t('access.hint') }}</p>
    <p v-if="hub.machines.length === 0" class="none">{{ t('settings.noMachines') }}</p>
    <div v-for="m in hub.machines" :key="m.id" class="block" :data-testid="`access-machine-${m.id}`">
      <button type="button" class="row" :aria-expanded="open === m.id" :disabled="hub.linkOf(m.id).status !== 'ready'" data-testid="access-show" @click="show(m.id)">
        <History :size="20" :stroke-width="2" class="ico" aria-hidden="true" />
        <span class="name">{{ m.alias ?? m.name }}</span>
        <span class="act">{{ hub.linkOf(m.id).status === 'ready' ? (open === m.id ? t('access.hide') : t('access.show')) : t('access.offline') }}</span>
      </button>
      <div v-if="open === m.id" class="body" data-testid="access-body">
        <p v-if="busy" class="none" role="status"><LoaderCircle :size="16" class="spin" aria-hidden="true" />{{ t('common.loading') }}</p>
        <p v-else-if="failed" class="none fail" role="alert">{{ t('access.failed') }}</p>
        <p v-else-if="rows.length === 0" class="none">{{ t('access.empty') }}</p>
        <ol v-else class="lines" data-testid="access-lines">
          <li v-for="(r, i) in rows" :key="`${r.at}:${i}`" class="line" :data-result="r.result">
            <span class="res" :class="RESULT[r.result].tone">
              <component :is="RESULT[r.result].icon" :size="14" :stroke-width="2.2" aria-hidden="true" />
              {{ t(`access.result.${r.result}`) }}
            </span>
            <span class="meta">{{ time(r.at) }}, {{ t(`access.via.${r.via}`) }}, {{ r.ip }}<template v-if="r.country"> [{{ r.country }}]</template></span>
            <span class="why">{{ whyText(r.why) }}<template v-if="r.n > 1">, {{ t('access.times', { n: r.n }) }}</template></span>
          </li>
        </ol>
      </div>
    </div>
  </div>
</template>

<style scoped>
.list {
  overflow: hidden;
}

.hint {
  margin: 0;
  padding: 12px 14px 4px;
  font-size: 13px;
  color: var(--ccm-ink-muted);
}

.none {
  display: flex;
  align-items: center;
  gap: 6px;
  margin: 0;
  padding: 12px 14px;
  color: var(--ccm-ink-muted);
}

.fail {
  color: var(--ccm-error);
}

.block {
  border-top: 1px solid var(--ccm-line);
}

.row {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  min-height: 52px;
  padding: 6px 14px;
  border: 0;
  background: transparent;
  color: inherit;
  text-align: left;
}

.row:disabled {
  opacity: 0.6;
}

.ico {
  flex: none;
  color: var(--ccm-ink-muted);
}

.name {
  flex: 1;
  min-width: 0;
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.act {
  flex: none;
  font-size: 13px;
  color: var(--ccm-accent);
}

.lines {
  margin: 0;
  padding: 0 0 6px;
  list-style: none;
}

.line {
  display: grid;
  gap: 2px;
  padding: 8px 14px;
  border-top: 1px solid var(--ccm-line);
  font-size: 13px;
  min-width: 0;
}

.res {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-weight: 600;
}

.res.ok {
  color: var(--ccm-accent);
}

.res.warn {
  color: var(--ccm-warning);
}

.res.muted {
  color: var(--ccm-ink-muted);
}

.meta,
.why {
  color: var(--ccm-ink-muted);
  overflow-wrap: anywhere;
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
