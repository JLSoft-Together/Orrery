<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { Bookmark, CircleAlert, Circle, FolderOpen, Gauge, LoaderCircle, RefreshCw, Send, Square, Video, X } from 'lucide-vue-next'
import type { QaCase, QaCaseLive, QaCaseRow } from '@ccm/shared'
import AppSelect from '../../../core/components/AppSelect.vue'
import { fileMention } from '@features/agent-tools'
import { inRoot, useRunStore } from '@features/run'
import { desktop } from '../../../core/lib/desktop'
import { androidDevices, casePrompt, clock, isPackage, newestCasePackage, qa, stampOf } from '../lib/qaLab'
import QaCaseTimeline from './QaCaseTimeline.vue'

const props = defineProps<{ root: string }>()
const { t } = useI18n()
const run = useRunStore()

const device = ref('')
const pkg = ref(newestCasePackage(Object.values(run.sessions), (d) => inRoot(d, props.root)))
const live = ref<QaCaseLive[]>([])
const segMs = ref(180_000)
const markNote = ref('')
const caseNote = ref('')
const busy = ref(false)
const now = ref(Date.now())
const cases = ref<QaCaseRow[]>([])
const opened = ref<QaCase | null>(null)
const error = ref<string | null>(null)
const note = ref<string | null>(null)
const videoLost = ref(false)
let timer: ReturnType<typeof setInterval> | null = null

const devices = computed(() => androidDevices(run.devices))
const deviceOptions = computed(() => [{ value: '', label: t('qaLab.noDevice') }, ...devices.value.map((d) => ({ value: d.id, label: d.name }))])
const deviceName = computed(() => devices.value.find((d) => d.id === device.value)?.name ?? device.value)
const mine = computed(() => live.value.find((l) => l.device === device.value && l.root === props.root) ?? live.value.find((l) => l.root === props.root) ?? null)
const elapsed = computed(() => (mine.value ? now.value - mine.value.startedAt : 0))
const liveTimeline = computed(() => (mine.value?.marks ?? []).map((m) => ({ type: 'mark' as const, ms: m.ms, label: m.note })))

watch(devices, (d) => {
  if (!device.value && d[0]) device.value = d[0].id
}, { immediate: true })

async function refresh(): Promise<void> {
  const s = await qa.caseState()
  if (s) {
    live.value = s.live
    segMs.value = s.segMs
  }
  const l = await qa.caseList(props.root)
  if (l.ok) cases.value = l.cases
}

onMounted(() => {
  void refresh()
  timer = setInterval(() => {
    if (mine.value) now.value = Date.now()
  }, 1000)
})
const off = qa.onEvent((e) => {
  if (e.kind !== 'case') return
  if (e.type === 'case-video-lost') videoLost.value = true
  void refresh()
})
onBeforeUnmount(() => {
  off()
  if (timer) clearInterval(timer)
})

async function start(): Promise<void> {
  error.value = null
  note.value = null
  videoLost.value = false
  busy.value = true
  try {
    const r = await qa.caseStart({ root: props.root, device: device.value, package: pkg.value.trim(), stamp: stampOf(new Date()), label: deviceName.value })
    if (!r.ok) error.value = r.error
    now.value = Date.now()
    await refresh()
  } finally {
    busy.value = false
  }
}

async function mark(): Promise<void> {
  if (!mine.value) return
  const r = await qa.caseMark(mine.value.device, markNote.value)
  if (!r.ok) error.value = r.error
  markNote.value = ''
  await refresh()
}

async function stop(): Promise<void> {
  if (!mine.value) return
  busy.value = true
  error.value = null
  try {
    const r = await qa.caseStop(mine.value.device, caseNote.value)
    if (r.ok) {
      opened.value = r.case
      caseNote.value = ''
    } else error.value = r.error
    await refresh()
  } finally {
    busy.value = false
  }
}

async function cancel(): Promise<void> {
  if (!mine.value) return
  await qa.caseCancel(mine.value.device)
  await refresh()
}

async function open(stamp: string): Promise<void> {
  const r = await qa.caseRead(props.root, stamp)
  if (r.ok) opened.value = r.case
  else error.value = r.error
}

async function sendTelegram(c: QaCase): Promise<void> {
  const r = await qa.caseSend(props.root, c.stamp, t('qaLab.case.caption', { app: c.package, n: c.crashes.length, m: c.marks.length }))
  if (r.ok) note.value = t('qaLab.case.sent')
  else error.value = r.error
}

function sendAgent(c: QaCase): void {
  const win = desktop?.platform === 'win32'
  const ok = run.fillAgent(props.root, (cwd) => casePrompt(c, (p) => fileMention(p, cwd, win)))
  if (ok) note.value = t('qaLab.filled')
  else error.value = 'noAgent'
}
</script>

<template>
  <div class="flex min-h-0 flex-col gap-3 text-xs" data-qa-case>
    <section v-if="!mine" class="flex flex-wrap items-end gap-2">
      <div class="flex flex-col gap-1">
        <span class="text-2xs font-semibold text-ink-faint">{{ t('qaLab.device') }}</span>
        <AppSelect v-model="device" :options="deviceOptions" :label="t('qaLab.device')" size="sm" data-qa-case-device />
      </div>
      <label class="flex flex-col gap-1">
        <span class="text-2xs font-semibold text-ink-faint">{{ t('qaLab.case.package') }}</span>
        <input v-model="pkg" maxlength="200" class="ccm-field w-52 text-xs" placeholder="com.example.app" data-qa-case-pkg />
      </label>
      <button type="button" class="ccm-btn ccm-btn-primary" :disabled="busy || !device || !isPackage(pkg.trim())" data-qa-case-start @click="start">
        <Circle :size="13" class="text-st-error" aria-hidden="true" />{{ t('qaLab.case.record') }}
      </button>
      <p class="basis-full text-2xs text-ink-faint">{{ t('qaLab.case.hint', { min: Math.round(segMs / 60000) }) }}</p>
    </section>

    <section v-else class="flex flex-col gap-2 rounded-inner border border-line p-2.5" data-qa-case-live>
      <div class="flex flex-wrap items-center gap-2">
        <span class="inline-flex items-center gap-1 font-medium text-st-error" role="status"><Video :size="13" aria-hidden="true" />{{ t('qaLab.case.recording') }} {{ clock(elapsed) }}</span>
        <span class="min-w-0 truncate text-ink-muted">{{ mine.package }}</span>
        <span class="ml-auto text-2xs text-ink-faint">{{ t('qaLab.case.segments', { n: mine.segments }) }}</span>
      </div>
      <p v-if="videoLost" class="inline-flex items-center gap-1 text-warning" role="alert"><CircleAlert :size="13" aria-hidden="true" />{{ t('qaLab.case.videoLost') }}</p>
      <QaCaseTimeline :items="liveTimeline" :duration="Math.max(elapsed, 1000)" :seg-ms="segMs" />
      <form class="flex flex-wrap items-center gap-2" @submit.prevent="mark">
        <input v-model="markNote" maxlength="200" class="ccm-field min-w-0 flex-1 text-xs" :placeholder="t('qaLab.case.markNote')" :aria-label="t('qaLab.case.markNote')" data-qa-case-mark-note />
        <button type="submit" class="ccm-btn" data-qa-case-mark><Bookmark :size="13" aria-hidden="true" />{{ t('qaLab.case.mark') }}</button>
      </form>
      <textarea v-model="caseNote" maxlength="2000" rows="2" class="ccm-field text-xs" :placeholder="t('qaLab.case.note')" :aria-label="t('qaLab.case.note')" data-qa-case-note />
      <div class="flex flex-wrap gap-2">
        <button type="button" class="ccm-btn ccm-btn-primary" :disabled="busy" data-qa-case-stop @click="stop">
          <LoaderCircle v-if="busy" :size="13" class="ccm-spin" aria-hidden="true" /><Square v-else :size="13" aria-hidden="true" />{{ t(busy ? 'qaLab.case.saving' : 'qaLab.case.stop') }}
        </button>
        <button type="button" class="ccm-btn" :disabled="busy" data-qa-case-cancel @click="cancel"><X :size="13" aria-hidden="true" />{{ t('qaLab.case.cancel') }}</button>
      </div>
    </section>

    <section v-if="opened" class="flex flex-col gap-2 rounded-inner border border-line p-2.5" data-qa-case-open>
      <div class="flex flex-wrap items-center gap-2">
        <h3 class="text-sm font-semibold text-ink">{{ opened.stamp }}</h3>
        <span class="text-ink-muted">{{ opened.package }}{{ opened.build.versionName ? ` ${opened.build.versionName}` : '' }}</span>
        <span class="text-ink-muted">{{ opened.device.label || opened.device.model }}{{ opened.device.android ? `, Android ${opened.device.android}` : '' }}</span>
        <button type="button" class="ccm-btn-plain ml-auto" :aria-label="t('qaLab.close')" :title="t('qaLab.close')" @click="opened = null"><X :size="13" aria-hidden="true" /></button>
      </div>
      <QaCaseTimeline :items="opened.timeline" :duration="opened.durationMs" :seg-ms="opened.segMs" />
      <dl class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1">
        <dt class="text-ink-faint"><Gauge :size="12" class="inline" aria-hidden="true" /> {{ t('qaLab.case.jank') }}</dt>
        <dd class="text-ink">{{ opened.jank ? t('qaLab.case.jankValue', { janky: opened.jank.janky, total: opened.jank.total, pct: opened.jank.jankyPct }) : t('qaLab.case.noData') }}</dd>
        <dt class="text-ink-faint">{{ t('qaLab.case.video') }}</dt>
        <dd class="break-all text-ink">{{ opened.videos.length ? opened.videos.join(', ') : t('qaLab.case.noData') }}</dd>
        <dt class="text-ink-faint">{{ t('qaLab.case.log') }}</dt>
        <dd class="text-ink">{{ t('qaLab.case.logLines', { n: opened.logLines }) }}</dd>
        <dt class="text-ink-faint"><FolderOpen :size="12" class="inline" aria-hidden="true" /> {{ t('qaLab.case.folder') }}</dt>
        <dd class="break-all text-ink-muted">{{ opened.dir }}</dd>
      </dl>
      <p v-if="opened.note" class="break-words text-ink-muted">{{ opened.note }}</p>
      <ul v-if="opened.crashes.length" class="flex flex-col gap-1" data-qa-case-crashes>
        <li v-for="c in opened.crashes" :key="c.key" class="flex min-w-0 flex-col gap-0.5 rounded-inner bg-fill px-2 py-1">
          <span class="inline-flex min-w-0 items-center gap-1 font-medium text-st-error"><CircleAlert :size="12" class="shrink-0" aria-hidden="true" /><span class="truncate">{{ c.head }}</span><span class="shrink-0">x{{ c.count }}</span></span>
          <span v-for="(l, i) in c.top.slice(1)" :key="i" class="truncate pl-4 font-mono text-2xs text-ink-muted">{{ l }}</span>
        </li>
      </ul>
      <p v-else class="text-st-done">{{ t('qaLab.case.noCrash') }}</p>
      <div class="flex flex-wrap gap-2">
        <button type="button" class="ccm-btn" data-qa-case-tg @click="sendTelegram(opened)"><Send :size="13" aria-hidden="true" />{{ t('qaLab.case.telegram') }}</button>
        <button type="button" class="ccm-btn" data-qa-case-agent @click="sendAgent(opened)"><Send :size="13" aria-hidden="true" />{{ t('qaLab.sendAgent') }}</button>
      </div>
    </section>

    <section class="flex flex-col gap-1">
      <div class="flex items-center gap-2">
        <h3 class="text-2xs font-semibold text-ink-faint">{{ t('qaLab.case.recent') }}</h3>
        <button type="button" class="ccm-btn-plain ml-auto" :title="t('qaLab.reload')" :aria-label="t('qaLab.reload')" @click="refresh"><RefreshCw :size="13" aria-hidden="true" /></button>
      </div>
      <p v-if="!cases.length" class="text-ink-muted">{{ t('qaLab.case.none') }}</p>
      <ul v-else class="divide-y divide-line rounded-inner border border-line">
        <li v-for="c in cases" :key="c.stamp">
          <button type="button" class="flex w-full min-w-0 flex-wrap items-center gap-2 px-2.5 py-1.5 text-left hover:bg-fill" :data-qa-case-row="c.stamp" @click="open(c.stamp)">
            <span class="font-medium text-ink">{{ c.stamp }}</span>
            <span class="min-w-0 flex-1 truncate text-ink-muted">{{ c.package }}, {{ c.device }}</span>
            <span class="text-ink-muted">{{ clock(c.durationMs) }}</span>
            <span class="inline-flex items-center gap-1" :class="c.crashes ? 'text-st-error' : 'text-st-done'"><CircleAlert v-if="c.crashes" :size="12" aria-hidden="true" />{{ t('qaLab.case.crashCount', { n: c.crashes }) }}</span>
            <span class="text-accent">{{ t('qaLab.case.markCount', { n: c.marks }) }}</span>
          </button>
        </li>
      </ul>
    </section>

    <p v-if="error" class="text-st-error" role="alert">{{ error === 'noAgent' ? t('qaLab.noAgent') : t('qaLab.error', { code: error }) }}</p>
    <p v-if="note" class="text-st-done" role="status">{{ note }}</p>
  </div>
</template>
