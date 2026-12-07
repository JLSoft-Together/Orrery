<script setup lang="ts">
import { computed, nextTick, onMounted, ref, shallowRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleAlert, CircleDot, LoaderCircle, RefreshCw, SquareTerminal, TriangleAlert, X } from 'lucide-vue-next'
import { cleanPanePrompt, type PtyPreset } from '@ccm/shared'
import { baseName, wtApprove } from '../../../core/lib/preview'
import { useSettingsStore } from '../../../core/stores/settings'
import { useUiStore } from '../../../core/stores/ui'
import SegmentedControl from '../../../core/components/ui/SegmentedControl.vue'
import { PtyConnection } from '../../workspace/lib/ptyClient'
import { useWorkspaceStore } from '../../workspace/stores/workspace'
import { joinSetup } from '../lib/worktreeFlow'
import { cutBody, ghIssueList, ghIssueView, issueBranch, issueErrKey, issuePrompt, wtErrKey, type GhIssue, type GhIssueRow } from '../lib/gitTools'

const props = defineProps<{ root: string }>()
const emit = defineEmits<{ close: [] }>()

const { t } = useI18n()
const settings = useSettingsStore()
const ui = useUiStore()
const workspace = useWorkspaceStore()

const card = ref<HTMLElement | null>(null)
const loading = ref(false)
const issues = shallowRef<GhIssueRow[] | null>(null)
const failure = ref<{ key: string; detail?: string } | null>(null)
const picked = ref<number | null>(null)
const reading = ref(false)
const current = shallowRef<GhIssue | null>(null)
const branch = ref('')
const agent = ref<PtyPreset>(workspace.preset === 'codex' ? 'codex' : 'claude')
const busy = ref(false)
const note = ref<string | null>(null)
let seq = 0

const agentOptions = computed(() => [
  { value: 'claude' as PtyPreset, label: t('workspace.preset.claude') },
  { value: 'codex' as PtyPreset, label: t('workspace.preset.codex') },
])

async function load(): Promise<void> {
  if (loading.value) return
  loading.value = true
  failure.value = null
  const r = await ghIssueList(props.root)
  loading.value = false
  if (r.ok) issues.value = r.issues
  else {
    issues.value = null
    failure.value = { key: issueErrKey(r.error), detail: r.detail }
  }
}

async function pick(row: GhIssueRow): Promise<void> {
  if (busy.value) return
  picked.value = row.number
  branch.value = issueBranch(row)
  current.value = null
  note.value = null
  reading.value = true
  const mine = ++seq
  const r = await ghIssueView(props.root, row.number)
  if (mine !== seq) return
  reading.value = false
  if (r.ok) current.value = r.issue
  else note.value = t(`v117git.issue.error.${issueErrKey(r.error)}.title`)
}

function signIn(): void {
  workspace.runScript(props.root, 'gh auth login', { typeOnly: true })
  ui.setView('workspace')
  emit('close')
}

async function create(): Promise<void> {
  const issue = current.value
  const name = branch.value.trim()
  if (!issue || !name || busy.value) return
  busy.value = true
  note.value = null
  try {
    const reply = await PtyConnection.request({ t: 'wt.add', cwd: props.root, branch: name, copy: [...settings.worktreeCopy] }, 130_000)
    if (reply?.t !== 'wt.added') {
      const code = reply?.t === 'wt.error' ? reply.code : undefined
      note.value = t(`v117git.issue.wt.${wtErrKey(code)}`, { detail: reply?.t === 'wt.error' ? (reply.detail ?? '') : '' })
      return
    }
    let line = ''
    if (reply.setup) {
      const approved = await wtApprove(props.root, 'setup')
      if (approved.ok) line = joinSetup(approved.commands)
    }
    const pane = workspace.launch(agent.value, reply.path)
    if (!pane) {
      note.value = t('v117git.issue.wt.pane')
      return
    }
    const words = {
      head: t('v117git.issue.prompt.head', { n: issue.number, title: issue.title }),
      untrusted: t('v117git.issue.prompt.untrusted'),
      cut: t('v117git.issue.prompt.cut'),
    }
    const prompt = cleanPanePrompt(issuePrompt(issue, words))
    if (prompt) workspace.update(pane.key, { prefill: prompt })
    if (line) workspace.runScript(reply.path, line)
    ui.setView('workspace')
    emit('close')
  } finally {
    busy.value = false
  }
}

function onKey(e: KeyboardEvent): void {
  if (e.key !== 'Escape' || busy.value) return
  e.preventDefault()
  e.stopPropagation()
  emit('close')
}

onMounted(async () => {
  void load()
  await nextTick()
  card.value?.focus()
})
</script>

<template>
  <Teleport to="body">
    <div class="fixed inset-0 z-50 grid place-items-center ccm-scrim p-4" data-issue-layer @pointerdown.self="!busy && emit('close')" @keydown="onKey">
      <div
        ref="card"
        tabindex="-1"
        class="ccm-sheet flex h-[min(84vh,640px)] w-[min(94vw,820px)] flex-col overflow-hidden outline-none"
        role="dialog"
        aria-modal="true"
        :aria-label="t('v117git.issue.title')"
        data-issue-open
      >
        <header class="flex h-11 shrink-0 items-center gap-2 border-b border-line pr-1.5 pl-3">
          <CircleDot :size="14" class="shrink-0 text-ink-muted" aria-hidden="true" />
          <h2 class="min-w-0 flex-1 truncate text-sm font-semibold text-ink">{{ `${t('v117git.issue.title')}, ${baseName(props.root)}` }}</h2>
          <button type="button" class="ccm-btn shrink-0" :disabled="loading || busy" data-issue-refresh @click="load">
            <RefreshCw :size="13" :class="loading ? 'ccm-spin' : ''" aria-hidden="true" />{{ t('v117git.issue.refresh') }}
          </button>
          <button type="button" class="ccm-btn-plain shrink-0" :title="t('v117git.issue.close')" :aria-label="t('v117git.issue.close')" :disabled="busy" @click="emit('close')">
            <X :size="14" aria-hidden="true" />
          </button>
        </header>

        <div v-if="failure" class="flex flex-1 flex-col items-center justify-center gap-2 p-6 text-center" role="alert" :data-issue-error="failure.key">
          <CircleAlert :size="20" class="text-warning" aria-hidden="true" />
          <p class="text-sm font-semibold text-ink">{{ t(`v117git.issue.error.${failure.key}.title`) }}</p>
          <p class="max-w-[52ch] text-xs text-ink-muted">{{ t(`v117git.issue.error.${failure.key}.hint`, { detail: failure.detail ?? '' }) }}</p>
          <button v-if="failure.key === 'gh_login'" type="button" class="ccm-btn" data-issue-signin @click="signIn">
            <SquareTerminal :size="13" aria-hidden="true" />{{ t('v117git.issue.openShell') }}
          </button>
        </div>

        <div v-else class="grid min-h-0 flex-1 grid-rows-[minmax(0,2fr)_minmax(0,3fr)] md:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] md:grid-rows-1">
          <section class="flex min-h-0 flex-col border-b border-line md:border-r md:border-b-0" :aria-label="t('v117git.issue.list')">
            <p v-if="loading && !issues" class="flex items-center gap-2 p-3 text-xs text-ink-muted" role="status"><LoaderCircle :size="13" class="ccm-spin" aria-hidden="true" />{{ t('v117git.issue.loading') }}</p>
            <p v-else-if="issues && !issues.length" class="p-3 text-xs text-ink-muted" data-issue-empty>{{ t('v117git.issue.empty') }}</p>
            <ul v-else class="ccm-scroll min-h-0 flex-1 overflow-y-auto p-1" role="listbox" :aria-label="t('v117git.issue.list')">
              <li v-for="row in issues ?? []" :key="row.number" role="option" :aria-selected="picked === row.number">
                <button
                  type="button"
                  class="flex w-full min-w-0 items-baseline gap-2 rounded-inner px-2 py-1.5 text-left text-xs hover:bg-fill"
                  :class="picked === row.number ? 'bg-accent-soft text-accent-ink' : 'text-ink'"
                  :disabled="busy"
                  :data-issue-row="row.number"
                  @click="pick(row)"
                >
                  <span class="shrink-0 text-ink-muted tabular-nums">#{{ row.number }}</span>
                  <span class="min-w-0 flex-1 truncate" :title="row.title">{{ row.title }}</span>
                  <span v-for="l in row.labels.slice(0, 2)" :key="l" class="hidden shrink-0 rounded-full bg-fill px-1.5 text-2xs text-ink-muted sm:inline">{{ l }}</span>
                </button>
              </li>
            </ul>
          </section>

          <section class="flex min-h-0 flex-col" :aria-label="t('v117git.issue.preview')">
            <p class="shrink-0 px-3 pt-2 text-2xs font-medium text-ink-muted uppercase">{{ t('v117git.issue.preview') }}</p>
            <p v-if="!picked" class="p-3 text-xs text-ink-muted">{{ t('v117git.issue.pick') }}</p>
            <p v-else-if="reading" class="flex items-center gap-2 p-3 text-xs text-ink-muted" role="status"><LoaderCircle :size="13" class="ccm-spin" aria-hidden="true" />{{ t('v117git.issue.reading') }}</p>
            <template v-else-if="current">
              <p class="shrink-0 truncate px-3 pt-1 text-sm font-medium text-ink" :title="current.title">#{{ current.number }} {{ current.title }}</p>
              <pre class="ccm-scroll mx-3 mt-2 min-h-0 flex-1 overflow-auto rounded-inner border border-line bg-fill p-2 font-mono text-2xs leading-relaxed break-words whitespace-pre-wrap text-ink" data-issue-body>{{ current.body }}</pre>
              <div class="mx-3 mt-2 flex shrink-0 items-start gap-2 rounded-inner bg-warning-soft px-2 py-1.5 text-2xs leading-relaxed text-warning" role="note" data-issue-untrusted>
                <TriangleAlert :size="13" class="mt-px shrink-0" aria-hidden="true" />
                <span class="min-w-0">{{ t('v117git.issue.untrusted') }}<template v-if="current.cut || cutBody(current.body).cut"> {{ t('v117git.issue.cut') }}</template></span>
              </div>
            </template>
          </section>
        </div>

        <footer v-if="!failure" class="flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 border-t border-line px-3 py-2">
          <label class="flex min-w-0 flex-[1_1_220px] items-center gap-2 text-2xs text-ink-muted">
            <span class="shrink-0">{{ t('v117git.issue.branch') }}</span>
            <input v-model="branch" type="text" class="ccm-field h-8 min-w-0 flex-1 font-mono text-xs" spellcheck="false" :disabled="busy || !current" data-issue-branch />
          </label>
          <SegmentedControl v-model="agent" :options="agentOptions" :label="t('v117git.issue.agent')" :disabled="busy" />
          <span class="flex-1" />
          <button type="button" class="ccm-btn shrink-0" :disabled="busy" @click="emit('close')">{{ t('v117git.issue.cancel') }}</button>
          <button type="button" class="ccm-btn ccm-btn-primary shrink-0" :disabled="busy || !current || !branch.trim()" data-issue-create @click="create">
            <LoaderCircle v-if="busy" :size="13" class="ccm-spin" aria-hidden="true" />{{ busy ? t('v117git.issue.creating') : t('v117git.issue.create') }}
          </button>
          <p class="w-full text-2xs text-ink-faint" :class="note ? 'text-warning' : ''" :role="note ? 'alert' : undefined" data-issue-note>{{ note ?? t('v117git.issue.prefilled') }}</p>
        </footer>
      </div>
    </div>
  </Teleport>
</template>
