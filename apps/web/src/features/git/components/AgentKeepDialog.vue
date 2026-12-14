<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleAlert, CircleCheck, GitMerge, LoaderCircle } from 'lucide-vue-next'
import SegmentedControl from '../../../core/components/ui/SegmentedControl.vue'
import { shortPath } from '../../../core/lib/format'
import { wtCleanup, wtMerge } from '../../../core/lib/preview'
import { PtyConnection } from '../../workspace/lib/ptyClient'
import { useWorkspaceStore } from '../../workspace/stores/workspace'
import { askCleanupWorktree } from '../lib/askCleanup'
import { cleanupWorktree, panesInside, type CleanupDeps } from '../lib/worktreeFlow'
import type { CompareSide } from '../composables/useCompareSides'

const props = defineProps<{ keep: CompareSide; others: CompareSide[] }>()
const emit = defineEmits<{ done: [merged: boolean] }>()
const { t } = useI18n()
const workspace = useWorkspaceStore()

type Phase = 'confirm' | 'merging' | 'others' | 'removing' | 'done'
const phase = ref<Phase>('confirm')
const mode = ref<'squash' | 'ff'>('squash')
const error = ref('')
const mergedNote = ref('')
const results = ref<{ branch: string; ok: boolean; text: string }[]>([])
const sheet = ref<HTMLElement | null>(null)

const branch = computed(() => props.keep.wt.branch ?? '')
const base = computed(() => (props.keep.cmp?.ok ? props.keep.cmp.base : ''))
const modes = computed(() => [
  { value: 'squash' as const, label: t('compareF7.keep.squash') },
  { value: 'ff' as const, label: t('compareF7.keep.ff') },
])

const losses = computed(() =>
  props.others.map((s) => {
    const ahead = s.cmp?.ok && !s.cmp.merged ? s.cmp.ahead : 0
    return { side: s, panes: panesInside(workspace.panes, s.wt.path).length, ahead, dirty: s.uncommitted ?? 0 }
  }),
)

async function merge(): Promise<void> {
  if (phase.value !== 'confirm' || !branch.value) return
  phase.value = 'merging'
  error.value = ''
  const res = await wtMerge(props.keep.cwd, branch.value, mode.value)
  if (!res.ok) {
    phase.value = 'confirm'
    if (res.error !== 'cancelled') error.value = t(`workspace.wt.merge.error.${res.error}`, { detail: res.detail ?? '' })
    return
  }
  mergedNote.value = t('compareF7.keep.merged', { branch: branch.value, hash: res.hash.slice(0, 7) })
  phase.value = props.others.length ? 'others' : 'done'
  await focusFirst()
}

const removeDeps = (cwd: string): CleanupDeps => ({
  check: (root, b) => wtCleanup(root, b, 'check'),
  run: (root, b) => wtCleanup(root, b, 'run'),
  panes: () => workspace.panes,
  closePanes: (keys) => workspace.requestClose(keys, () => false, { record: false }),
  remove: async (_root, target) => (await PtyConnection.request({ t: 'wt.remove', cwd, path: target }, 130_000)) as never,
  wait: (ms) => new Promise((resolve) => setTimeout(resolve, ms)),
})

async function removeOthers(): Promise<void> {
  if (phase.value !== 'others') return
  phase.value = 'removing'
  const out: { branch: string; ok: boolean; text: string }[] = []
  for (const s of props.others) {
    const b = s.wt.branch ?? ''
    const res = await cleanupWorktree(s.cwd, b, removeDeps(s.cwd))
    out.push(res.ok ? { branch: b, ok: true, text: t('compareF7.keep.removed', { branch: b }) } : { branch: b, ok: false, text: t('compareF7.keep.failed', { branch: b, error: t(`workspace.wt.cleanup.error.${res.error}`, { detail: res.detail ?? '' }) }) })
  }
  results.value = out
  phase.value = 'done'
  await focusFirst()
}

function cleanKept(): void {
  emit('done', true)
  void askCleanupWorktree(props.keep.cwd, branch.value, { squashed: mode.value === 'squash' })
}

function close(): void {
  if (phase.value === 'merging' || phase.value === 'removing') return
  emit('done', phase.value === 'others' || phase.value === 'done')
}

async function focusFirst(): Promise<void> {
  await nextTick()
  sheet.value?.querySelector<HTMLElement>('[data-keep-primary]')?.focus()
}

function onKey(e: KeyboardEvent): void {
  if (e.key !== 'Escape') return
  e.preventDefault()
  e.stopPropagation()
  close()
}

onMounted(focusFirst)
</script>

<template>
  <Teleport to="body">
    <div class="ccm-scrim fixed inset-0 z-[60] flex items-center justify-center p-4" data-agent-keep @click.self="close" @keydown="onKey">
      <div ref="sheet" class="ccm-sheet flex max-h-[86vh] w-full max-w-[520px] flex-col gap-3 overflow-y-auto p-5" role="alertdialog" aria-modal="true" aria-labelledby="agent-keep-title">
        <div class="flex items-start gap-3">
          <GitMerge :size="20" class="mt-0.5 shrink-0 text-ink-muted" aria-hidden="true" />
          <h2 id="agent-keep-title" class="min-w-0 break-words text-base font-semibold text-ink">{{ t('compareF7.keep.title', { side: keep.letter, branch }) }}</h2>
        </div>

        <template v-if="phase === 'confirm' || phase === 'merging'">
          <p class="text-sm text-ink-muted">{{ t('compareF7.keep.mergeBody', { branch, base: base || '?' }) }}</p>
          <p v-if="keep.uncommitted" class="flex items-start gap-1.5 text-sm text-st-waiting" data-keep-uncommitted>
            <CircleAlert :size="14" class="mt-0.5 shrink-0" aria-hidden="true" />{{ t('compareF7.keep.uncommitted', { side: keep.letter, n: keep.uncommitted }, keep.uncommitted) }}
          </p>
          <SegmentedControl v-model="mode" :options="modes" :label="t('compareF7.keep.mode')" :disabled="phase === 'merging'" />
          <p v-if="error" class="flex items-start gap-1.5 text-sm text-st-error" role="alert"><CircleAlert :size="14" class="mt-0.5 shrink-0" aria-hidden="true" />{{ error }}</p>
          <div class="flex justify-end gap-2 pt-1">
            <button type="button" class="ccm-btn" :disabled="phase === 'merging'" @click="close">{{ t('compareF7.keep.cancel') }}</button>
            <button type="button" class="ccm-btn ccm-btn-primary gap-1" :disabled="phase === 'merging'" data-keep-primary data-keep-merge @click="merge">
              <LoaderCircle v-if="phase === 'merging'" :size="13" class="ccm-spin" aria-hidden="true" />{{ phase === 'merging' ? t('compareF7.keep.merging') : t('compareF7.keep.merge') }}
            </button>
          </div>
        </template>

        <template v-else>
          <p class="flex items-center gap-1.5 text-sm text-st-done" role="status"><CircleCheck :size="14" class="shrink-0" aria-hidden="true" />{{ mergedNote }}</p>
          <template v-if="phase === 'others' || phase === 'removing'">
            <h3 class="text-sm font-semibold text-ink">{{ t('compareF7.keep.othersTitle') }}</h3>
            <p class="text-sm text-ink-muted">{{ t('compareF7.keep.othersBody') }}</p>
            <ul class="flex flex-col gap-2" data-keep-losses>
              <li v-for="l in losses" :key="l.side.key" class="rounded-inner border border-line p-2.5 text-xs text-ink-muted">
                <p class="mb-1 font-medium text-ink">{{ l.side.letter }}: {{ l.side.wt.branch }}</p>
                <ul class="flex list-disc flex-col gap-0.5 pl-4">
                  <li v-if="l.panes">{{ t('compareF7.keep.lossPanes', { n: l.panes }, l.panes) }}</li>
                  <li>{{ t('compareF7.keep.lossFolder', { path: shortPath(l.side.wt.path) }) }}</li>
                  <li v-if="l.ahead">{{ t('compareF7.keep.lossCommits', { n: l.ahead, branch: l.side.wt.branch }, l.ahead) }}</li>
                  <li v-if="l.dirty" class="text-st-waiting">{{ t('compareF7.keep.lossDirty', { n: l.dirty }, l.dirty) }}</li>
                  <li>{{ t('compareF7.keep.lossCleanup') }}</li>
                </ul>
              </li>
            </ul>
            <div class="flex justify-end gap-2 pt-1">
              <button type="button" class="ccm-btn" :disabled="phase === 'removing'" data-keep-primary @click="close">{{ t('compareF7.keep.keepOthers') }}</button>
              <button type="button" class="ccm-btn ccm-btn-danger gap-1" :disabled="phase === 'removing'" data-keep-remove @click="removeOthers">
                <LoaderCircle v-if="phase === 'removing'" :size="13" class="ccm-spin" aria-hidden="true" />{{ phase === 'removing' ? t('compareF7.keep.removing') : t('compareF7.keep.removeOthers') }}
              </button>
            </div>
          </template>
          <template v-else>
            <ul v-if="results.length" class="flex flex-col gap-1 text-sm" role="status">
              <li v-for="r in results" :key="r.branch" class="flex items-start gap-1.5" :class="r.ok ? 'text-st-done' : 'text-st-error'">
                <component :is="r.ok ? CircleCheck : CircleAlert" :size="14" class="mt-0.5 shrink-0" aria-hidden="true" />{{ r.text }}
              </li>
            </ul>
            <div class="flex justify-end gap-2 pt-1">
              <button type="button" class="ccm-btn" @click="cleanKept">{{ t('compareF7.keep.cleanupKept', { side: keep.letter }) }}</button>
              <button type="button" class="ccm-btn ccm-btn-primary" data-keep-primary @click="close">{{ t('compareF7.keep.done') }}</button>
            </div>
          </template>
        </template>
      </div>
    </div>
  </Teleport>
</template>
