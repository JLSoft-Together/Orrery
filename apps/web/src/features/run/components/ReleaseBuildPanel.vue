<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleCheck, CircleStop, CircleX, Copy, FolderOpen, Hammer, LoaderCircle, RefreshCw, Send, TriangleAlert } from 'lucide-vue-next'
import type { PreflightRow, ReleaseArtifact, ReleaseBuildPlan, ReleaseFileInfo, ReleaseVariant } from '@ccm/shared'
import { desktop } from '../../../core/lib/desktop'
import { fmtSize } from '../../devices/lib/apkSize'
import { useRunStore } from '../stores/run'
import { apkPathOf } from '../lib/runApk'
import { canBuild, deltaText, fileInfo, lastRelease, liveRelease, loadPlan, rowParams, rowTone, startBuild, versionLabel } from '../lib/releaseBuild'
import AppSelect from '../../../core/components/AppSelect.vue'
import ReviewChip from './ReviewChip.vue'

const props = defineProps<{ root: string }>()
const emit = defineEmits<{ send: [path: string] }>()
const { t, te, locale } = useI18n()
const run = useRunStore()
const ICON = { ok: CircleCheck, warn: TriangleAlert, fail: CircleX }

const plan = ref<ReleaseBuildPlan | null>(null)
const checking = ref(false)
const appDir = ref('')
const variant = ref<ReleaseVariant>('release')
const artifact = ref<ReleaseArtifact>('apk')
const starting = ref(false)
const error = ref<string | null>(null)
const info = ref<ReleaseFileInfo | null>(null)
const copied = ref(false)

async function refresh(): Promise<void> {
  checking.value = true
  try {
    plan.value = await loadPlan(props.root)
    const apps = plan.value.ok ? plan.value.apps : []
    if (!apps.some((a) => a.dir === appDir.value)) appDir.value = apps[0]?.dir ?? ''
  } finally {
    checking.value = false
  }
}
onMounted(refresh)

const apps = computed(() => (plan.value?.ok ? plan.value.apps : []))
const app = computed(() => apps.value.find((a) => a.dir === appDir.value) ?? null)
const sessions = computed(() => run.sessionsFor(props.root))
const live = computed(() => liveRelease(sessions.value))
const last = computed(() => lastRelease(sessions.value))
const lastPath = computed(() => (last.value && last.value.state === 'stopped' ? apkPathOf(last.value) : null))
const ready = computed(() => canBuild(app.value, variant.value) && !live.value && !starting.value)

watch(
  lastPath,
  async (p) => {
    info.value = null
    if (!p) return
    const r = await fileInfo(props.root, p)
    if (r.ok && lastPath.value === p) info.value = r
  },
  { immediate: true },
)
watch(app, (a) => {
  if (a && !a.variants.includes(variant.value)) variant.value = 'release'
})

function detailText(r: PreflightRow): string {
  const key = `releaseTools.build.detail.${r.id}.${r.detail}`
  return te(key) ? t(key, rowParams(r)) : r.detail
}

async function build(): Promise<void> {
  if (!app.value || !ready.value) return
  starting.value = true
  error.value = null
  try {
    const res = await startBuild({ root: props.root, app: app.value.dir, variant: variant.value, artifact: artifact.value })
    if (res.ok) {
      if (res.sessionId) run.focusSession(props.root, res.sessionId)
    } else {
      error.value = res.code
      if (res.code === 'preflight') void refresh()
    }
  } finally {
    starting.value = false
  }
}

const stop = (): void => void (live.value && run.stop(live.value.id, props.root))

async function copySha(): Promise<void> {
  if (!info.value?.sha256) return
  await navigator.clipboard?.writeText(info.value.sha256).catch(() => undefined)
  copied.value = true
  setTimeout(() => (copied.value = false), 1500)
}

const reveal = (): void => void (info.value && desktop?.reveal?.(info.value.path))
const errorText = computed(() => (error.value ? (te(`releaseTools.build.error.${error.value}`) ? t(`releaseTools.build.error.${error.value}`) : t('releaseTools.build.error.spawn')) : ''))
const prevLabel = computed(() => (info.value?.prev ? (info.value.prev.versionName ?? info.value.prev.name) : ''))
</script>

<template>
  <div class="flex min-h-0 flex-col gap-3" data-release-build>
    <p v-if="checking && !plan" class="flex items-center gap-2 text-xs text-ink-muted" role="status"><LoaderCircle :size="13" class="ccm-spin" aria-hidden="true" />{{ t('releaseTools.build.checking') }}</p>
    <p v-else-if="plan && !apps.length" class="text-xs text-ink-muted" data-release-no-app>{{ t('releaseTools.build.noApp') }}</p>
    <template v-if="app">
      <div class="flex flex-wrap items-end gap-3 text-xs">
        <div v-if="apps.length > 1" class="flex min-w-0 flex-col gap-1">
          <span class="text-2xs font-semibold text-ink-faint">{{ t('releaseTools.build.app') }}</span>
          <AppSelect v-model="appDir" :options="apps.map((a) => ({ value: a.dir, label: a.name }))" :label="t('releaseTools.build.app')" size="sm" data-release-app />
        </div>
        <div class="flex flex-col gap-1">
          <span class="text-2xs font-semibold text-ink-faint">{{ t('releaseTools.build.variant') }}</span>
          <div class="ccm-seg flex" role="radiogroup" :aria-label="t('releaseTools.build.variant')">
            <button v-for="v in (['release', 'noAds'] as const)" :key="v" type="button" role="radio" :aria-checked="variant === v" :disabled="!app.variants.includes(v)" class="px-2.5 py-1 text-xs" :class="variant === v ? 'bg-fill text-ink' : 'text-ink-muted'" :title="!app.variants.includes(v) ? t('releaseTools.build.noAdsMissing') : undefined" :data-release-variant="v" @click="variant = v">
              {{ t(`releaseTools.build.variants.${v}`) }}
            </button>
          </div>
        </div>
        <div class="flex flex-col gap-1">
          <span class="text-2xs font-semibold text-ink-faint">{{ t('releaseTools.build.artifact') }}</span>
          <div class="ccm-seg flex" role="radiogroup" :aria-label="t('releaseTools.build.artifact')">
            <button v-for="a in (['apk', 'aab'] as const)" :key="a" type="button" role="radio" :aria-checked="artifact === a" class="px-2.5 py-1 text-xs" :class="artifact === a ? 'bg-fill text-ink' : 'text-ink-muted'" :data-release-artifact="a" @click="artifact = a">{{ a.toUpperCase() }}</button>
          </div>
        </div>
        <span class="flex min-w-0 flex-col gap-1">
          <span class="text-2xs font-semibold text-ink-faint">{{ versionLabel(app.version) }}</span>
          <ReviewChip :root="root" :app="root" :version="versionLabel(app.version)" />
        </span>
      </div>

      <section class="flex flex-col gap-1.5" :aria-label="t('releaseTools.build.preflight')">
        <div class="flex items-center gap-2">
          <h3 class="text-2xs font-semibold text-ink-faint">{{ t('releaseTools.build.preflight') }}</h3>
          <span class="inline-flex items-center gap-1 text-xs font-medium" :class="app.green ? 'text-st-done' : 'text-st-error'" data-release-green :data-green="app.green">
            <component :is="app.green ? CircleCheck : CircleX" :size="13" aria-hidden="true" />{{ t(app.green ? 'releaseTools.build.green' : 'releaseTools.build.blocked') }}
          </span>
          <button type="button" class="ccm-btn-plain ml-auto" :disabled="checking" data-release-refresh @click="refresh">
            <RefreshCw :size="13" :class="checking ? 'ccm-spin' : ''" aria-hidden="true" /><span class="text-xs">{{ t('releaseTools.build.refresh') }}</span>
          </button>
        </div>
        <ul class="divide-y divide-line rounded-inner border border-line text-xs">
          <li v-for="r in app.rows" :key="r.id" class="flex min-w-0 items-start gap-2 px-2.5 py-1.5" :data-release-row="r.id" :data-status="r.status">
            <span class="w-36 shrink-0 font-medium text-ink">{{ t(`releaseTools.build.row.${r.id}`) }}</span>
            <span class="inline-flex w-24 shrink-0 items-center gap-1 font-medium" :class="rowTone(r.status)"><component :is="ICON[r.status]" :size="13" aria-hidden="true" />{{ t(`releaseTools.build.status.${r.status}`) }}</span>
            <span class="min-w-0 flex-1 break-words text-ink-muted" :title="r.file ?? undefined">{{ detailText(r) }}</span>
          </li>
        </ul>
      </section>

      <div class="flex flex-wrap items-center gap-2">
        <button type="button" class="ccm-btn ccm-btn-primary" :disabled="!ready" data-release-start @click="build">
          <LoaderCircle v-if="starting" :size="13" class="ccm-spin" aria-hidden="true" /><Hammer v-else :size="13" aria-hidden="true" />{{ t(starting ? 'releaseTools.build.starting' : 'releaseTools.build.start') }}
        </button>
        <button v-if="live" type="button" class="ccm-btn" data-release-stop @click="stop"><CircleStop :size="13" aria-hidden="true" />{{ t('releaseTools.stop') }}</button>
        <span v-if="live" class="inline-flex items-center gap-1 text-xs text-ink-muted" role="status"><LoaderCircle :size="13" class="ccm-spin" aria-hidden="true" />{{ t('releaseTools.build.running') }}</span>
        <span class="text-2xs text-ink-faint">{{ t('releaseTools.build.timeout') }}</span>
      </div>
      <p v-if="errorText" class="flex items-start gap-1.5 text-xs text-st-error" role="alert" data-release-error><CircleX :size="14" class="mt-px shrink-0" aria-hidden="true" />{{ errorText }}</p>
      <p class="text-2xs text-ink-faint">{{ t('releaseTools.build.note') }}</p>
    </template>

    <section v-if="info" class="flex flex-col gap-1.5 rounded-inner border border-line p-3 text-xs" data-release-result>
      <h3 class="text-2xs font-semibold text-ink-faint">{{ t('releaseTools.build.result') }}</h3>
      <p class="break-all font-mono text-ink" :title="info.path">{{ info.name }}</p>
      <p class="text-ink-muted">{{ t('releaseTools.build.size') }}: {{ fmtSize(info.size, locale) }}</p>
      <p class="text-ink-muted" data-release-delta>
        {{ t('releaseTools.build.delta') }}:
        {{ info.prev ? t('releaseTools.build.deltaPrev', { delta: deltaText(info.delta, locale), prev: prevLabel }) : t('releaseTools.build.deltaNone') }}
      </p>
      <p v-if="info.sha256" class="flex min-w-0 items-center gap-1.5 text-ink-muted">
        <span class="shrink-0">{{ t('releaseTools.build.sha') }}:</span><span class="min-w-0 truncate font-mono" :title="info.sha256" data-release-sha>{{ info.sha256 }}</span>
        <button type="button" class="ccm-btn-plain shrink-0" :title="t('releaseTools.build.copy')" :aria-label="t('releaseTools.build.copy')" @click="copySha"><Copy :size="12" aria-hidden="true" /></button>
        <span v-if="copied" class="text-2xs text-st-done" role="status">{{ t('releaseTools.build.copied') }}</span>
      </p>
      <div class="flex flex-wrap gap-2 pt-1">
        <button type="button" class="ccm-btn" data-release-reveal @click="reveal"><FolderOpen :size="13" aria-hidden="true" />{{ t('releaseTools.build.reveal') }}</button>
        <button type="button" class="ccm-btn" data-release-to-send @click="emit('send', info.path)"><Send :size="13" aria-hidden="true" />{{ t('releaseTools.build.send') }}</button>
      </div>
    </section>
  </div>
</template>
