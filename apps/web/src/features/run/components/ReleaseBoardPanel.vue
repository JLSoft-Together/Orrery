<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { Bug, CircleCheck, CircleDashed, CircleX, ClipboardCheck, FilePen, GitCommitHorizontal, Hammer, ListChecks, LoaderCircle, Package, PlayCircle, RefreshCw, Send, ShieldCheck, TriangleAlert, Video } from 'lucide-vue-next'
import type { gen } from '@ccm/shared'
import AppSelect from '../../../core/components/AppSelect.vue'
import { fmtSize } from '../../devices/lib/apkSize'
import { applyBump, buildTone, caseTone, commitGroups, crashTone, isFailure, loadBoard, planBump, preflightTone, qaTone, scnTone, stateTone, STEP_IDS, stepState, TONE_CLASS, versionText, type StepId, type Tone } from '../lib/releaseBoard'
import ReviewChip from './ReviewChip.vue'

const props = defineProps<{ root: string }>()
const emit = defineEmits<{ check: []; tab: [tab: 'build' | 'send'] }>()
const { t, te, locale } = useI18n()
const STATE_ICON = { done: CircleCheck, ready: PlayCircle, wait: CircleDashed, warn: TriangleAlert, fail: CircleX }
const TONE_ICON: Record<Tone, typeof CircleCheck> = { ok: CircleCheck, warn: TriangleAlert, fail: CircleX, idle: CircleDashed, none: CircleDashed }
const STEP_ICON = { check: ShieldCheck, bump: FilePen, build: Hammer, send: Send }

const board = ref<gen.ReleaseBoard | null>(null)
const error = ref<string | null>(null)
const loading = ref(false)
const appDir = ref('')
const showCommits = ref(false)
const bump = ref<gen.ReleaseBump | null>(null)
const bumpBusy = ref(false)
const bumpError = ref<string | null>(null)
const written = ref<string | null>(null)

async function refresh(): Promise<void> {
  loading.value = true
  try {
    const r = await loadBoard(props.root)
    if (isFailure(r)) {
      error.value = r.error
      board.value = null
      return
    }
    error.value = null
    board.value = r as gen.ReleaseBoard
    if (!board.value.apps.some((a) => a.dir === appDir.value)) appDir.value = board.value.apps[0]?.dir ?? ''
  } finally {
    loading.value = false
  }
}
onMounted(refresh)
watch(() => props.root, refresh)
watch(appDir, () => {
  bump.value = null
  bumpError.value = null
})

const apps = computed(() => board.value?.apps ?? [])
const app = computed(() => apps.value.find((a) => a.dir === appDir.value) ?? null)
const appOptions = computed(() => apps.value.map((a) => ({ value: a.dir, label: `${a.name} (${a.kind})` })))
const git = computed(() => board.value?.git ?? null)
const groups = computed(() => (git.value ? commitGroups(git.value) : []))
const qa = computed(() => board.value?.qa ?? null)
const crash = computed(() => board.value?.crash ?? null)
const when = (ms: number): string => new Date(ms).toLocaleString(locale.value, { dateStyle: 'short', timeStyle: 'short' })

const bumpText = (code: string): string => (te(`releaseTools.board.bump.errors.${code}`) ? t(`releaseTools.board.bump.errors.${code}`) : t('releaseTools.board.bump.failed', { code }))

async function runStep(id: StepId): Promise<void> {
  if (id === 'check') emit('check')
  else if (id === 'build' || id === 'send') emit('tab', id)
  else await startBump()
}

async function startBump(): Promise<void> {
  if (!app.value) return
  bumpBusy.value = true
  bumpError.value = null
  written.value = null
  try {
    const r = await planBump(props.root, app.value.dir)
    if (isFailure(r)) bumpError.value = r.error
    else bump.value = r as gen.ReleaseBump
  } finally {
    bumpBusy.value = false
  }
}

async function writeBump(): Promise<void> {
  if (!app.value || !bump.value) return
  bumpBusy.value = true
  try {
    const r = await applyBump(props.root, app.value.dir, bump.value.from)
    if (isFailure(r)) {
      if (r.error !== 'cancelled') bumpError.value = r.error
      return
    }
    written.value = r.file
    bump.value = null
    await refresh()
  } finally {
    bumpBusy.value = false
  }
}
</script>

<template>
  <div class="flex flex-col gap-4 text-xs" data-release-board>
    <div class="flex flex-wrap items-center gap-2">
      <AppSelect v-if="apps.length > 1" v-model="appDir" :options="appOptions" :label="t('releaseTools.board.app')" size="sm" data-board-app />
      <span v-if="app" class="min-w-0 truncate font-semibold text-ink" data-board-app-name>{{ app.name }}</span>
      <span v-if="app" class="ccm-chip font-semibold text-ink" data-board-version>{{ versionText(app.version) || t('releaseTools.board.none') }}</span>
      <button type="button" class="ccm-btn-plain ml-auto" :disabled="loading" :title="t('releaseTools.board.refresh')" :aria-label="t('releaseTools.board.refresh')" data-board-refresh @click="refresh">
        <LoaderCircle v-if="loading" :size="13" class="ccm-spin" aria-hidden="true" /><RefreshCw v-else :size="13" aria-hidden="true" />
      </button>
    </div>

    <p v-if="error" class="text-st-error" role="alert">{{ t('releaseTools.board.error', { code: error }) }}</p>
    <p v-else-if="board && !apps.length" class="text-ink-muted" data-board-empty>{{ t('releaseTools.board.empty') }}</p>

    <section v-if="git" class="flex flex-col gap-1.5" data-board-git>
      <div class="flex flex-wrap items-center gap-2">
        <GitCommitHorizontal :size="13" class="text-ink-muted" aria-hidden="true" />
        <span v-if="!git.available" class="text-ink-faint">{{ t('releaseTools.board.noGit') }}</span>
        <template v-else>
          <span class="text-ink">{{ git.tag ? t('releaseTools.board.sinceTag', { tag: git.tag, n: git.total }, git.total) : t('releaseTools.board.noTag', { n: git.total }, git.total) }}</span>
          <span class="ccm-chip text-st-done">{{ t('releaseTools.board.feat', { n: git.feat }) }}</span>
          <span class="ccm-chip text-warning">{{ t('releaseTools.board.fix', { n: git.fix }) }}</span>
          <span class="ccm-chip text-ink-muted">{{ t('releaseTools.board.other', { n: git.other }) }}</span>
          <button v-if="git.commits.length" type="button" class="ccm-btn-plain" :aria-expanded="showCommits" data-board-commits-toggle @click="showCommits = !showCommits">{{ t(showCommits ? 'releaseTools.board.hideCommits' : 'releaseTools.board.showCommits') }}</button>
        </template>
      </div>
      <div v-if="showCommits" class="flex flex-col gap-2 rounded-inner border border-line p-2" data-board-commits>
        <div v-for="g in groups" :key="g.kind" class="flex flex-col gap-0.5">
          <h3 class="text-2xs font-semibold text-ink-faint">{{ t(`releaseTools.board.group.${g.kind}`) }}</h3>
          <p v-for="c in g.items" :key="c.hash + c.subject" class="min-w-0 break-words text-ink"><span class="mr-1.5 text-ink-faint">{{ c.hash }}</span>{{ c.subject }}</p>
        </div>
      </div>
    </section>

    <template v-if="app">
      <ol class="grid grid-cols-2 gap-2 @lg:grid-cols-4" data-board-steps>
        <li v-for="(id, i) in STEP_IDS" :key="id">
          <button type="button" class="ccm-panel flex w-full flex-col items-start gap-1 px-3 py-2 text-left" :data-board-step="id" :data-state="stepState(app, id)" :disabled="bumpBusy && id === 'bump'" @click="runStep(id)">
            <span class="inline-flex items-center gap-1.5 font-semibold text-ink"><component :is="STEP_ICON[id]" :size="13" aria-hidden="true" />{{ i + 1 }}. {{ t(`releaseTools.board.steps.${id}`) }}</span>
            <span class="inline-flex items-center gap-1 text-2xs font-medium" :class="TONE_CLASS[stateTone(stepState(app, id))]">
              <component :is="STATE_ICON[stepState(app, id)]" :size="12" aria-hidden="true" />{{ t(`releaseTools.board.states.${stepState(app, id)}`) }}
            </span>
          </button>
        </li>
      </ol>

      <section v-if="bump || bumpError || written" class="flex flex-col gap-2 rounded-inner border border-line p-3" data-board-bump>
        <template v-if="bump">
          <p class="text-ink">{{ t('releaseTools.board.bump.preview', { from: versionText(bump.from), to: versionText(bump.to) }) }}</p>
          <p class="break-all text-ink-muted">{{ bump.file }}</p>
          <pre class="ccm-scroll overflow-x-auto rounded-inner bg-fill p-2 text-2xs" data-board-diff><template v-for="l in bump.lines" :key="l.line"><span class="text-st-error">- {{ l.before }}</span>
<span class="text-st-done">+ {{ l.after }}</span>
</template></pre>
          <p class="text-ink-muted">{{ t('releaseTools.board.bump.note') }}</p>
          <div class="flex flex-wrap gap-2">
            <button type="button" class="ccm-btn ccm-btn-primary" :disabled="bumpBusy" data-board-bump-apply @click="writeBump">
              <LoaderCircle v-if="bumpBusy" :size="13" class="ccm-spin" aria-hidden="true" /><FilePen v-else :size="13" aria-hidden="true" />{{ t('releaseTools.board.bump.apply') }}
            </button>
            <button type="button" class="ccm-btn" :disabled="bumpBusy" data-board-bump-cancel @click="bump = null">{{ t('releaseTools.board.bump.cancel') }}</button>
          </div>
        </template>
        <p v-if="bumpError" class="text-st-error" role="alert">{{ bumpText(bumpError) }}</p>
        <p v-if="written" class="inline-flex items-center gap-1 break-all text-st-done" role="status" data-board-bump-done><CircleCheck :size="13" aria-hidden="true" />{{ t('releaseTools.board.bump.done', { file: written }) }}</p>
      </section>

      <dl class="grid grid-cols-1 gap-x-4 gap-y-2 @lg:grid-cols-[auto_1fr]" data-board-status>
        <dt class="inline-flex items-center gap-1.5 font-semibold text-ink-faint"><Package :size="13" aria-hidden="true" />{{ t('releaseTools.board.lastBuild') }}</dt>
        <dd class="inline-flex min-w-0 flex-wrap items-center gap-1.5" :class="TONE_CLASS[buildTone(app.lastBuild)]" data-board-row="build">
          <component :is="TONE_ICON[buildTone(app.lastBuild)]" :size="13" aria-hidden="true" />
          <template v-if="app.lastBuild">
            <span class="font-medium">{{ te(`releaseTools.board.buildStatus.${app.lastBuild.status}`) ? t(`releaseTools.board.buildStatus.${app.lastBuild.status}`) : app.lastBuild.status }}</span>
            <span class="min-w-0 truncate text-ink">{{ app.lastBuild.name }}</span>
            <span class="text-ink-muted">{{ versionText({ name: app.lastBuild.versionName, code: app.lastBuild.versionCode === null ? null : Number(app.lastBuild.versionCode) }) }}</span>
            <span v-if="app.lastBuild.fileSize !== null" class="text-ink-muted">{{ fmtSize(app.lastBuild.fileSize, locale) }}</span>
            <span class="text-ink-faint">{{ when(app.lastBuild.at) }}</span>
          </template>
          <span v-else>{{ t('releaseTools.board.none') }}</span>
        </dd>

        <dt class="inline-flex items-center gap-1.5 font-semibold text-ink-faint"><ShieldCheck :size="13" aria-hidden="true" />{{ t('releaseTools.board.preflight') }}</dt>
        <dd class="inline-flex items-center gap-1.5" :class="TONE_CLASS[preflightTone(app.preflight)]" data-board-row="preflight">
          <component :is="TONE_ICON[preflightTone(app.preflight)]" :size="13" aria-hidden="true" />{{ t('releaseTools.board.preflightCounts', { fail: app.preflight.fail, warn: app.preflight.warn }) }}
        </dd>

        <dt class="inline-flex items-center gap-1.5 font-semibold text-ink-faint"><ClipboardCheck :size="13" aria-hidden="true" />{{ t('releaseTools.review.label') }}</dt>
        <dd class="min-w-0" data-board-row="review"><ReviewChip v-if="app.label" :root="root" :app="root" :version="app.label" /><span v-else class="text-ink-faint">{{ t('releaseTools.board.none') }}</span></dd>

        <dt class="inline-flex items-center gap-1.5 font-semibold text-ink-faint"><ListChecks :size="13" aria-hidden="true" />{{ t('releaseTools.board.qa') }}</dt>
        <dd class="inline-flex flex-wrap items-center gap-1.5" :class="TONE_CLASS[qaTone(qa?.checklist ?? null)]" data-board-row="qa">
          <component :is="TONE_ICON[qaTone(qa?.checklist ?? null)]" :size="13" aria-hidden="true" />
          <template v-if="qa?.checklist?.exists">
            <span v-if="qa.checklist.lastRun">{{ t('releaseTools.board.qaRun', { fails: qa.checklist.lastRun.fails, checked: qa.checklist.lastRun.checked, total: qa.checklist.lastRun.total }) }}</span>
            <span v-else>{{ t('releaseTools.board.qaNotRun', { n: qa.checklist.items }) }}</span>
          </template>
          <span v-else>{{ t('releaseTools.board.none') }}</span>
        </dd>

        <dt class="inline-flex items-center gap-1.5 font-semibold text-ink-faint"><PlayCircle :size="13" aria-hidden="true" />{{ t('releaseTools.board.scenarios') }}</dt>
        <dd class="inline-flex flex-wrap items-center gap-1.5" :class="TONE_CLASS[scnTone(qa?.scenarios ?? null)]" data-board-row="scenarios">
          <component :is="TONE_ICON[scnTone(qa?.scenarios ?? null)]" :size="13" aria-hidden="true" />
          <template v-if="qa?.scenarios?.count">
            <span>{{ t('releaseTools.board.scnCount', { n: qa.scenarios.count }, qa.scenarios.count) }}</span>
            <span v-if="qa.scenarios.last">{{ t('releaseTools.board.scnLast', { passed: qa.scenarios.last.passed, failed: qa.scenarios.last.failed }) }}</span>
            <span v-else class="text-ink-faint">{{ t('releaseTools.board.notRun') }}</span>
          </template>
          <span v-else>{{ t('releaseTools.board.none') }}</span>
        </dd>

        <dt class="inline-flex items-center gap-1.5 font-semibold text-ink-faint"><Video :size="13" aria-hidden="true" />{{ t('releaseTools.board.cases') }}</dt>
        <dd class="inline-flex flex-wrap items-center gap-1.5" :class="TONE_CLASS[caseTone(qa?.cases ?? null)]" data-board-row="cases">
          <component :is="TONE_ICON[caseTone(qa?.cases ?? null)]" :size="13" aria-hidden="true" />
          <span v-if="qa?.cases?.latest">{{ t('releaseTools.board.caseLatest', { n: qa.cases.count, crashes: qa.cases.latest.crashes }) }}</span>
          <span v-else>{{ t('releaseTools.board.none') }}</span>
        </dd>

        <dt class="inline-flex items-center gap-1.5 font-semibold text-ink-faint"><Bug :size="13" aria-hidden="true" />{{ t('releaseTools.board.crash') }}</dt>
        <dd class="inline-flex min-w-0 flex-wrap items-center gap-1.5" :class="TONE_CLASS[crashTone(crash)]" data-board-row="crash">
          <component :is="TONE_ICON[crashTone(crash)]" :size="13" aria-hidden="true" />
          <template v-if="crash && (crash.sigs || crash.live)">
            <span>{{ t('releaseTools.board.crashSigs', { sigs: crash.sigs, total: crash.total }) }}</span>
            <span v-if="crash.top" class="min-w-0 truncate text-ink-muted">{{ crash.top }}</span>
            <span v-if="crash.live" class="text-ink-muted">{{ t('releaseTools.board.crashLive', { n: crash.live }) }}</span>
          </template>
          <span v-else>{{ t('releaseTools.board.none') }}</span>
        </dd>
      </dl>
    </template>
  </div>
</template>
