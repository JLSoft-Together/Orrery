<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleCheck, CircleDashed, CircleX, FileText, LoaderCircle, Play, RefreshCw, Send, SkipForward, Square } from 'lucide-vue-next'
import type { QaScenario, QaScnList, QaScnResult } from '@ccm/shared'
import AppSelect from '../../../core/components/AppSelect.vue'
import { fileMention } from '@features/agent-tools'
import { useRunStore } from '@features/run'
import { desktop } from '../../../core/lib/desktop'
import { androidDevices, dayOf, failedShots, qa, scenarioPrompt, stampOf, stepStates, type StepState } from '../lib/qaLab'
import QaShot from './QaShot.vue'

const props = defineProps<{ root: string }>()
const { t } = useI18n()
const run = useRunStore()
const ICON = { pass: CircleCheck, fail: CircleX, skip: SkipForward, wait: CircleDashed, run: LoaderCircle }
const TONE: Record<StepState, string> = { pass: 'text-st-done', fail: 'text-st-error', skip: 'text-ink-faint', wait: 'text-ink-faint', run: 'text-accent' }

const list = ref<QaScnList | null>(null)
const picked = ref<Set<string>>(new Set())
const focus = ref<string | null>(null)
const device = ref('')
const stamp = ref<string | null>(null)
const results = ref<Record<string, QaScnResult>>({})
const current = ref<string | null>(null)
const running = ref(false)
const error = ref<string | null>(null)
const note = ref<string | null>(null)

const scenarios = computed<QaScenario[]>(() => (list.value?.ok ? list.value.scenarios : []))
const devices = computed(() => androidDevices(run.devices))
const deviceOptions = computed(() => [{ value: '', label: t('qaLab.noDevice') }, ...devices.value.map((d) => ({ value: d.id, label: d.name }))])
const deviceName = computed(() => devices.value.find((d) => d.id === device.value)?.name ?? '')
const shown = computed(() => scenarios.value.find((s) => s.flow === focus.value) ?? null)
const shownResult = computed(() => (focus.value ? (results.value[focus.value] ?? null) : null))
const states = computed(() => (shown.value ? stepStates(shown.value.ops, shownResult.value, current.value === shown.value.flow) : []))
const canRun = computed(() => !!list.value?.ok && list.value.runner && list.value.node && !!device.value && picked.value.size > 0 && !running.value)

async function load(): Promise<void> {
  list.value = await qa.scnList(props.root)
  if (!list.value.ok) return
  running.value = list.value.running
  if (!picked.value.size) picked.value = new Set(list.value.scenarios.filter((s) => !s.error).map((s) => s.flow))
  focus.value ??= list.value.scenarios[0]?.flow ?? null
  if (list.value.last && !stamp.value) {
    stamp.value = list.value.last.stamp
    results.value = Object.fromEntries(list.value.last.flows.map((f) => [f.flow, f]))
  }
}
onMounted(load)
watch(devices, (d) => {
  if (!device.value && d[0]) device.value = d[0].id
}, { immediate: true })

const off = qa.onEvent((e) => {
  if (e.kind !== 'scenario' || e.root !== props.root) return
  if (e.type === 'flow-start') {
    current.value = e.flow
    focus.value = e.flow
    delete results.value[e.flow]
  } else if (e.type === 'flow-done') results.value = { ...results.value, [e.flow]: e.result }
  else {
    running.value = false
    current.value = null
  }
})
onBeforeUnmount(off)

function toggle(flow: string): void {
  const next = new Set(picked.value)
  if (next.has(flow)) next.delete(flow)
  else next.add(flow)
  picked.value = next
}

async function start(): Promise<void> {
  error.value = null
  note.value = null
  const s = stampOf(new Date())
  const flows = scenarios.value.filter((x) => picked.value.has(x.flow)).map((x) => x.flow)
  const r = await qa.scnRun({ root: props.root, stamp: s, device: device.value, label: deviceName.value, flows })
  if (!r.ok) {
    error.value = r.error
    return
  }
  stamp.value = s
  results.value = {}
  running.value = true
}

async function stop(): Promise<void> {
  await qa.scnStop(props.root)
}

async function exportMd(): Promise<void> {
  if (!stamp.value) return
  const r = await qa.scnExport(props.root, stamp.value, dayOf(new Date()))
  if (r.ok) note.value = t('qaLab.scn.exported', { file: r.file })
  else error.value = r.error
}

function sendAgent(r: QaScnResult): void {
  const win = desktop?.platform === 'win32'
  const ok = run.fillAgent(props.root, (cwd) => scenarioPrompt(r, deviceName.value || t('qaLab.device'), (p) => fileMention(p, cwd, win)))
  note.value = ok ? t('qaLab.filled') : null
  if (!ok) error.value = 'noAgent'
}

function flowState(flow: string): StepState {
  const r = results.value[flow]
  if (r) return r.ok ? 'pass' : 'fail'
  return current.value === flow ? 'run' : 'wait'
}
</script>

<template>
  <div class="flex min-h-0 flex-col gap-3 text-xs" data-qa-scn>
    <p v-if="list && !list.ok" class="text-st-error" role="alert">{{ t('qaLab.error', { code: list.error }) }}</p>
    <template v-else-if="list?.ok">
      <p v-if="!list.runner" class="text-warning" role="alert" data-qa-scn-norunner>{{ t('qaLab.scn.noRunner') }}</p>
      <p v-else-if="!list.node" class="text-warning" role="alert">{{ t('qaLab.scn.noNode') }}</p>
      <div class="flex flex-wrap items-end gap-2">
        <div class="flex flex-col gap-1">
          <span class="text-2xs font-semibold text-ink-faint">{{ t('qaLab.device') }}</span>
          <AppSelect v-model="device" :options="deviceOptions" :label="t('qaLab.device')" size="sm" data-qa-scn-device />
        </div>
        <button v-if="!running" type="button" class="ccm-btn ccm-btn-primary" :disabled="!canRun" data-qa-scn-run @click="start"><Play :size="13" aria-hidden="true" />{{ t('qaLab.scn.run', { n: picked.size }) }}</button>
        <button v-else type="button" class="ccm-btn ccm-btn-danger" data-qa-scn-stop @click="stop"><Square :size="13" aria-hidden="true" />{{ t('qaLab.scn.stop') }}</button>
        <button type="button" class="ccm-btn" :disabled="!stamp || running" data-qa-scn-export @click="exportMd"><FileText :size="13" aria-hidden="true" />{{ t('qaLab.scn.export') }}</button>
        <button type="button" class="ccm-btn-plain ml-auto" :title="t('qaLab.reload')" :aria-label="t('qaLab.reload')" @click="load"><RefreshCw :size="13" aria-hidden="true" /></button>
      </div>
      <p v-if="!scenarios.length" class="text-ink-muted" data-qa-scn-empty>{{ t('qaLab.scn.empty', { dir: list.dir }) }}</p>
      <div v-else class="grid min-h-0 gap-3 @lg:grid-cols-[200px_minmax(0,1fr)]">
        <ul class="flex flex-col gap-0.5" :aria-label="t('qaLab.scn.list')">
          <li v-for="s in scenarios" :key="s.flow" class="flex min-w-0 items-center gap-1.5 rounded-inner px-1.5 py-1" :class="focus === s.flow ? 'bg-fill' : ''" :data-qa-scn-flow="s.flow" :data-state="flowState(s.flow)">
            <input type="checkbox" class="size-3.5 shrink-0 accent-accent" :checked="picked.has(s.flow)" :disabled="!!s.error || running" :aria-label="t('qaLab.scn.pick', { name: s.name ?? s.flow })" @change="toggle(s.flow)" />
            <button type="button" class="flex min-w-0 flex-1 items-center gap-1.5 text-left" @click="focus = s.flow">
              <span class="min-w-0 flex-1 truncate text-ink" :title="s.file">{{ s.name ?? s.flow }}</span>
              <span class="inline-flex shrink-0 items-center gap-0.5 text-2xs" :class="TONE[flowState(s.flow)]">
                <component :is="ICON[flowState(s.flow)]" :size="12" :class="flowState(s.flow) === 'run' ? 'ccm-spin' : ''" aria-hidden="true" />{{ t(`qaLab.state.${flowState(s.flow)}`) }}
              </span>
            </button>
          </li>
        </ul>
        <section v-if="shown" class="flex min-w-0 flex-col gap-2" data-qa-scn-detail>
          <h3 class="truncate text-sm font-semibold text-ink">{{ shown.name ?? shown.flow }}</h3>
          <p v-if="shown.error" class="text-st-error" role="alert">{{ t('qaLab.scn.bad', { code: shown.error }) }}</p>
          <p v-if="shownResult?.error" class="text-st-error" role="alert">{{ t('qaLab.error', { code: shownResult.error }) }}</p>
          <ol class="flex flex-col gap-1 border-l border-line pl-3">
            <li v-for="(op, i) in shown.ops" :key="i" class="flex min-w-0 flex-col gap-0.5" :data-qa-step="i + 1" :data-state="states[i]">
              <span class="flex min-w-0 items-center gap-1.5">
                <component :is="ICON[states[i] ?? 'wait']" :size="13" class="shrink-0" :class="[TONE[states[i] ?? 'wait'], states[i] === 'run' ? 'ccm-spin' : '']" aria-hidden="true" />
                <span class="shrink-0 text-ink-faint">{{ i + 1 }}</span>
                <span class="font-medium text-ink">{{ op }}</span>
                <span class="min-w-0 flex-1 truncate text-ink-muted">{{ shownResult?.steps.find((x) => x.i === i + 1)?.arg }}</span>
                <span class="shrink-0" :class="TONE[states[i] ?? 'wait']">{{ t(`qaLab.state.${states[i] ?? 'wait'}`) }}</span>
              </span>
              <span v-if="shownResult?.steps.find((x) => x.i === i + 1)?.msg" class="break-words pl-5 text-2xs text-ink-muted">{{ shownResult?.steps.find((x) => x.i === i + 1)?.msg }}</span>
            </li>
          </ol>
          <p v-if="running && current === shown.flow" class="text-2xs text-ink-muted">{{ t('qaLab.scn.ticksAfter') }}</p>
          <template v-if="shownResult && !shownResult.ok">
            <ul v-if="shownResult.failures.length" class="flex flex-col gap-0.5 text-st-error">
              <li v-for="(f, i) in shownResult.failures" :key="i" class="break-words">{{ f }}</li>
            </ul>
            <div v-for="s in failedShots(shownResult)" :key="s.name" class="flex flex-col gap-1" data-qa-scn-diff>
              <span class="text-2xs font-semibold text-ink-faint">{{ t('qaLab.scn.shotDiff', { name: s.name, pct: s.ratio == null ? '-' : (s.ratio * 100).toFixed(2) }) }}</span>
              <div class="grid grid-cols-3 gap-2">
                <QaShot :root="root" :path="s.baseline" :label="t('qaLab.scn.baseline')" />
                <QaShot :root="root" :path="s.file" :label="t('qaLab.scn.current')" />
                <QaShot :root="root" :path="s.diff" :label="t('qaLab.scn.diff')" />
              </div>
            </div>
            <QaShot v-if="shownResult.failShot" class="max-w-48" :root="root" :path="shownResult.failShot" :label="t('qaLab.scn.failShot')" />
            <div v-if="shownResult.logMarks?.length" class="flex flex-col gap-1">
              <span class="text-2xs font-semibold text-ink-faint">{{ t('qaLab.scn.logMarks') }}</span>
              <pre class="ccm-scroll max-h-40 overflow-auto rounded-inner bg-fill p-2 font-mono text-2xs whitespace-pre-wrap break-all text-ink-muted">{{ shownResult.logMarks.join('\n') }}</pre>
            </div>
            <button type="button" class="ccm-btn self-start" data-qa-scn-agent @click="sendAgent(shownResult)"><Send :size="13" aria-hidden="true" />{{ t('qaLab.sendAgent') }}</button>
          </template>
          <div v-else-if="shownResult?.shots.length" class="grid grid-cols-3 gap-2 @lg:grid-cols-4">
            <QaShot v-for="s in shownResult.shots" :key="s.name" :root="root" :path="s.file" :label="s.name" />
          </div>
        </section>
      </div>
      <p class="text-2xs text-ink-faint">{{ t('qaLab.scn.keep') }}</p>
    </template>
    <p v-if="error" class="text-st-error" role="alert">{{ error === 'noAgent' ? t('qaLab.noAgent') : t('qaLab.error', { code: error }) }}</p>
    <p v-if="note" class="break-all text-st-done" role="status">{{ note }}</p>
  </div>
</template>
