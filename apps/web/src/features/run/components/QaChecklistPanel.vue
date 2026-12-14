<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { Camera, CircleCheck, CircleDashed, CircleX, FilePlus, FileText, ListChecks, LoaderCircle, RefreshCw, RotateCcw, SkipForward } from 'lucide-vue-next'
import type { QaItem, QaLoadResult, QaMark } from '@ccm/shared'
import AppSelect from '../../../core/components/AppSelect.vue'
import { useRunStore } from '../stores/run'
import { usbDevices } from '../lib/releaseSend'
import { counts, createChecklist, exportQa, groupByScreen, loadChecklist, loadSession, mark, reportFail, saveSession, stampOf, whenOf, type QaSession } from '../lib/qaChecklist'

const props = defineProps<{ root: string }>()
const { t, locale } = useI18n()
const run = useRunStore()
const MARK_ICON = { pass: CircleCheck, fail: CircleX, skip: SkipForward }
const MARK_TONE = { pass: 'text-st-done', fail: 'text-st-error', skip: 'text-ink-muted' }

const loaded = ref<QaLoadResult | null>(null)
const busy = ref(false)
const session = ref<QaSession>(loadSession(props.root) ?? { stamp: stampOf(new Date()), build: '', results: {} })
const device = ref('')
const failing = ref<string | null>(null)
const note = ref('')
const saving = ref(false)
const lastFail = ref<{ id: string; shot: string | null; todo: string | null; tried: boolean } | null>(null)
const exported = ref<string | null>(null)
const error = ref<string | null>(null)

const lang = computed(() => (String(locale.value).startsWith('vi') ? 'vi' : 'en'))
async function load(create = false): Promise<void> {
  busy.value = true
  try {
    loaded.value = await (create ? createChecklist(props.root, lang.value) : loadChecklist(props.root, lang.value))
  } finally {
    busy.value = false
  }
}
onMounted(() => load())

const items = computed<QaItem[]>(() => (loaded.value?.ok ? loaded.value.items : []))
const groups = computed(() => groupByScreen(items.value))
const tally = computed(() => counts(items.value, session.value.results))
const devices = computed(() => usbDevices(run.devices))
const deviceOptions = computed(() => [{ value: '', label: t('releaseTools.qa.noDevice') }, ...devices.value.map((d) => ({ value: d.id, label: d.name }))])

watch(session, (s) => saveSession(props.root, s), { deep: true })

function setMark(it: QaItem, m: QaMark | null): void {
  if (m === 'fail') {
    failing.value = it.id
    note.value = session.value.results[it.id]?.note ?? ''
    return
  }
  session.value.results = mark(session.value.results, it.id, m)
}

async function saveFail(it: QaItem): Promise<void> {
  saving.value = true
  error.value = null
  try {
    const r = await reportFail({ root: props.root, stamp: session.value.stamp, device: device.value || null, item: { ...it }, note: note.value })
    if (!r.ok) {
      error.value = r.error
      session.value.results = mark(session.value.results, it.id, 'fail', { note: note.value })
    } else {
      session.value.results = mark(session.value.results, it.id, 'fail', { note: note.value, shot: r.shot })
      lastFail.value = { id: it.id, shot: r.shot, todo: r.todo, tried: r.shotTried }
    }
    failing.value = null
  } finally {
    saving.value = false
  }
}

async function exportReport(): Promise<void> {
  error.value = null
  const now = new Date()
  const r = await exportQa({ root: props.root, stamp: session.value.stamp, build: session.value.build, when: whenOf(now), lang: lang.value, results: session.value.results })
  if (r.ok) exported.value = t('releaseTools.qa.exported', { file: r.file, fails: r.fails })
  else error.value = r.error
}

function newSession(): void {
  session.value = { stamp: stampOf(new Date()), build: session.value.build, results: {} }
  exported.value = null
  lastFail.value = null
}
</script>

<template>
  <div class="flex min-h-0 flex-col gap-3 text-xs" data-qa-checklist>
    <div class="flex flex-wrap items-center gap-2">
      <FileText :size="13" class="shrink-0 text-ink-muted" aria-hidden="true" />
      <span v-if="loaded?.ok" class="min-w-0 flex-1 truncate text-ink-muted" :title="loaded.file" data-qa-source :data-source="loaded.source">{{ loaded.exists ? loaded.file : t('releaseTools.qa.template') }}</span>
      <span v-else-if="loaded && !loaded.ok" class="min-w-0 flex-1 text-st-error" role="alert">{{ loaded.error === 'parse' ? t('releaseTools.qa.parse') : t('releaseTools.qa.error', { code: loaded.error }) }}</span>
      <span v-else class="flex-1" />
      <button v-if="loaded?.ok && !loaded.exists" type="button" class="ccm-btn" :disabled="busy" data-qa-create @click="load(true)"><FilePlus :size="13" aria-hidden="true" />{{ t('releaseTools.qa.create') }}</button>
      <button type="button" class="ccm-btn-plain" :disabled="busy" data-qa-reload @click="load()"><RefreshCw :size="13" :class="busy ? 'ccm-spin' : ''" aria-hidden="true" /><span>{{ t('releaseTools.qa.reload') }}</span></button>
    </div>

    <div class="flex flex-wrap items-end gap-3">
      <label class="flex flex-col gap-1">
        <span class="text-2xs font-semibold text-ink-faint">{{ t('releaseTools.qa.build') }}</span>
        <input v-model="session.build" maxlength="64" class="ccm-field w-36 text-xs" :placeholder="t('releaseTools.qa.buildHint')" data-qa-build />
      </label>
      <div class="flex flex-col gap-1">
        <span class="text-2xs font-semibold text-ink-faint">{{ t('releaseTools.qa.device') }}</span>
        <AppSelect v-model="device" :options="deviceOptions" :label="t('releaseTools.qa.device')" size="sm" data-qa-device />
      </div>
      <span class="ml-auto inline-flex items-center gap-1 text-ink-muted" role="status" data-qa-counts><ListChecks :size="13" aria-hidden="true" />{{ t('releaseTools.qa.counts', { ...tally }) }}</span>
    </div>

    <section v-for="g in groups" :key="g.screen" class="flex flex-col gap-1" :data-qa-screen="g.screen">
      <h3 class="text-2xs font-semibold text-ink-faint">{{ g.screen }}</h3>
      <ul class="divide-y divide-line rounded-inner border border-line">
        <li v-for="it in g.items" :key="it.id" class="flex flex-col gap-1.5 px-2.5 py-1.5" :data-qa-item="it.id" :data-mark="session.results[it.id]?.mark ?? 'open'">
          <div class="flex min-w-0 flex-wrap items-start gap-2">
            <span class="min-w-0 flex-1">
              <span class="block break-words text-ink">
                <span v-if="it.tag" class="ccm-chip mr-1 text-2xs text-ink-muted">{{ t(`releaseTools.qa.tags.${it.tag}`) }}</span>{{ it.step }}
              </span>
              <span v-if="it.expect" class="block break-words text-ink-muted">{{ t('releaseTools.qa.expect') }}: {{ it.expect }}</span>
            </span>
            <span class="inline-flex shrink-0 items-center gap-1 font-medium" :class="session.results[it.id] ? MARK_TONE[session.results[it.id]!.mark] : 'text-ink-faint'">
              <component :is="session.results[it.id] ? MARK_ICON[session.results[it.id]!.mark] : CircleDashed" :size="13" aria-hidden="true" />{{ t(`releaseTools.qa.marks.${session.results[it.id]?.mark ?? 'open'}`) }}
            </span>
            <span class="flex shrink-0 gap-1">
              <button v-for="m in (['pass', 'fail', 'skip'] as const)" :key="m" type="button" class="ccm-btn-plain" :aria-pressed="session.results[it.id]?.mark === m" :title="t(`releaseTools.qa.${m}`)" :aria-label="`${t(`releaseTools.qa.${m}`)}: ${it.step}`" :data-qa-mark="m" @click="setMark(it, m)">
                <component :is="MARK_ICON[m]" :size="13" aria-hidden="true" /><span class="hidden @lg:inline">{{ t(`releaseTools.qa.${m}`) }}</span>
              </button>
              <button v-if="session.results[it.id]" type="button" class="ccm-btn-plain" :title="t('releaseTools.qa.clear')" :aria-label="t('releaseTools.qa.clear')" @click="setMark(it, null)"><RotateCcw :size="13" aria-hidden="true" /></button>
            </span>
          </div>
          <form v-if="failing === it.id" class="flex flex-wrap items-center gap-2" data-qa-fail-form @submit.prevent="saveFail(it)">
            <input v-model="note" maxlength="200" class="ccm-field min-w-0 flex-1 text-xs" :placeholder="t('releaseTools.qa.note')" :aria-label="t('releaseTools.qa.note')" data-qa-note />
            <button type="submit" class="ccm-btn" :disabled="saving" data-qa-save-fail>
              <LoaderCircle v-if="saving" :size="13" class="ccm-spin" aria-hidden="true" /><Camera v-else-if="device" :size="13" aria-hidden="true" /><CircleX v-else :size="13" aria-hidden="true" />{{ t(saving ? 'releaseTools.qa.saving' : 'releaseTools.qa.saveFail') }}
            </button>
          </form>
          <p v-else-if="session.results[it.id]?.note" class="break-words text-2xs text-ink-muted">{{ session.results[it.id]!.note }}</p>
          <p v-if="lastFail?.id === it.id" class="flex flex-wrap gap-3 text-2xs text-ink-muted" role="status" data-qa-fail-done>
            <span v-if="lastFail.tried" class="inline-flex items-center gap-1" :class="lastFail.shot ? 'text-st-done' : 'text-warning'"><Camera :size="12" aria-hidden="true" />{{ t(lastFail.shot ? 'releaseTools.qa.shot' : 'releaseTools.qa.shotFailed') }}</span>
            <span v-if="lastFail.todo" class="inline-flex items-center gap-1 text-st-done"><CircleCheck :size="12" aria-hidden="true" />{{ t('releaseTools.qa.todo', { id: lastFail.todo }) }}</span>
          </p>
        </li>
      </ul>
    </section>

    <p v-if="error" class="text-st-error" role="alert">{{ t('releaseTools.qa.error', { code: error }) }}</p>
    <div class="flex flex-wrap items-center gap-2">
      <button type="button" class="ccm-btn ccm-btn-primary" :disabled="!items.length" data-qa-export @click="exportReport"><FileText :size="13" aria-hidden="true" />{{ t('releaseTools.qa.export') }}</button>
      <button type="button" class="ccm-btn" data-qa-new @click="newSession"><RotateCcw :size="13" aria-hidden="true" />{{ t('releaseTools.qa.newSession') }}</button>
      <span v-if="exported" class="min-w-0 break-all text-st-done" role="status" data-qa-exported>{{ exported }}</span>
    </div>
  </div>
</template>
