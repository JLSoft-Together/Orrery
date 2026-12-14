<script setup lang="ts">
import { SettingHint } from '@features/settings'
import { ref, type Component } from 'vue'
import { useI18n } from 'vue-i18n'
import { Ban, CircleAlert, CircleCheck, CircleSlash, History, LogOut, RefreshCw, UserX } from 'lucide-vue-next'
import type { RemoteGuardLogLine, RemoteGuardOp, RemoteGuardResult } from '@ccm/shared'
import { notMeOp } from '../lib/remoteGuard'

defineProps<{ log: RemoteGuardLogLine[]; busy: boolean }>()
const emit = defineEmits<{ refresh: []; run: [op: RemoteGuardOp] }>()
const { t, te, locale } = useI18n()

const asking = ref<string | null>(null)

const RESULT: Record<RemoteGuardResult, { icon: Component; cls: string }> = {
  ok: { icon: CircleCheck, cls: 'text-success' },
  fail: { icon: CircleAlert, cls: 'text-warning' },
  blocked: { icon: Ban, cls: 'text-warning' },
  denied: { icon: CircleSlash, cls: 'text-ink-muted' },
  closed: { icon: LogOut, cls: 'text-ink-muted' },
}

const time = (sec: number): string => new Date(sec * 1000).toLocaleString(locale.value, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit', second: '2-digit' })
const whyText = (why: string): string => {
  const key = `remoteV98.guard.why.${why}`
  return te(key) ? t(key) : why
}
const rowKey = (line: RemoteGuardLogLine, i: number): string => `${line.at}:${i}`

function ask(line: RemoteGuardLogLine): string {
  const op = notMeOp(line)
  if (op?.device && op.ip) return t('remoteV98.guard.log.notMeAsk')
  if (op?.device) return t('remoteV98.guard.log.notMeAskDevice', { name: line.device ?? op.device })
  return t('remoteV98.guard.log.notMeAskIp', { ip: line.ip })
}

function yes(line: RemoteGuardLogLine): string {
  const op = notMeOp(line)
  if (op?.device && op.ip) return t('remoteV98.guard.log.notMeYes')
  return t(op?.device ? 'remoteV98.guard.log.notMeRevoke' : 'remoteV98.guard.log.notMeBlock')
}

function confirm(line: RemoteGuardLogLine): void {
  const op = notMeOp(line)
  asking.value = null
  if (op) emit('run', op)
}
</script>

<template>
  <div data-remote-access-log>
    <div class="flex items-center gap-2 px-3 py-2">
      <SettingHint class="min-w-0 flex-1 text-2xs text-ink-muted" :text="t('stHint.accessLog')" :info="t('remoteV98.guard.log.hint')" />
      <button type="button" class="ccm-btn shrink-0" :disabled="busy" data-remote-access-refresh @click="emit('refresh')">
        <RefreshCw :size="13" aria-hidden="true" />
        {{ t('remoteV98.guard.log.refresh') }}
      </button>
    </div>
    <ol v-if="log.length" class="ccm-scroll max-h-72 divide-y divide-line overflow-x-hidden overflow-y-auto border-t border-line" data-remote-access-lines>
      <li v-for="(line, i) in log" :key="rowKey(line, i)" class="px-3 py-1.5 text-xs" :data-result="line.result">
        <div class="flex items-baseline gap-2">
          <time class="shrink-0 font-mono text-2xs text-ink-faint tabular-nums" :datetime="new Date(line.at * 1000).toISOString()">{{ time(line.at) }}</time>
          <span class="inline-flex shrink-0 items-center gap-1 font-medium" :class="RESULT[line.result]?.cls ?? 'text-ink-muted'">
            <component :is="RESULT[line.result]?.icon ?? CircleAlert" :size="12" aria-hidden="true" />
            {{ t(`remoteV98.guard.log.result.${line.result}`) }}
          </span>
          <span class="shrink-0 font-mono text-2xs" :title="line.ip">{{ line.ip }}<template v-if="line.country"> [{{ line.country }}]</template></span>
          <span class="shrink-0 text-2xs text-ink-faint">{{ t(`remoteV98.guard.log.via.${line.via}`) }}</span>
          <span class="min-w-0 flex-1 truncate text-ink-muted" :title="line.device ? `${line.device}, ${whyText(line.why)}` : whyText(line.why)">
            <template v-if="line.device">{{ line.device }}, </template>{{ whyText(line.why) }}
          </span>
          <span v-if="(line.n ?? 1) > 1" class="shrink-0 text-2xs text-ink-faint tabular-nums" data-remote-access-times>{{ t('remoteV98.guard.log.times', { n: line.n }) }}</span>
          <button
            v-if="notMeOp(line) && asking !== rowKey(line, i)"
            type="button"
            class="ccm-btn shrink-0 px-1.5 py-0 text-2xs"
            :disabled="busy"
            :aria-label="t('remoteV98.guard.log.notMeLabel', { what: line.device ?? line.ip })"
            data-remote-access-not-me
            @click="asking = rowKey(line, i)"
          >
            <UserX :size="12" aria-hidden="true" />
            {{ t('remoteV98.guard.log.notMe') }}
          </button>
        </div>
        <div v-if="asking === rowKey(line, i)" class="mt-1.5 flex flex-wrap items-center justify-end gap-2" role="group" :aria-label="ask(line)" data-remote-access-ask>
          <span class="min-w-0 flex-1 text-xs text-ink-muted">{{ ask(line) }}</span>
          <button type="button" class="ccm-btn ccm-btn-danger" :disabled="busy" data-remote-access-not-me-yes @click="confirm(line)">{{ yes(line) }}</button>
          <button type="button" class="ccm-btn" :disabled="busy" @click="asking = null">{{ t('remoteV98.guard.log.cancel') }}</button>
        </div>
      </li>
    </ol>
    <div v-else class="flex items-center gap-3 border-t border-line px-3 py-3 text-sm text-ink-muted" role="status" data-remote-access-empty>
      <History :size="18" class="shrink-0" aria-hidden="true" />
      <span>{{ t('remoteV98.guard.log.empty') }}</span>
    </div>
  </div>
</template>
