<script setup lang="ts">
import { computed, inject, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { ArrowDown, Check, FilePen, FolderGit2, Layers, Play, Trash2 } from 'lucide-vue-next'
import { dirKey } from '../../../core/stores/favorites'
import { changesStatus, hasChanges } from '../../../core/lib/preview'
import { WS_VIEW } from '../composables/view/useWorkspaceView'
import { useProjectSets } from '../composables/useProjectSets'
import { folderName, gitState, planItem, type GitChipState, type GitSummary, type ProjectSet } from '../lib/projectSets'
import { hasLayouts, listLayouts, type SavedLayout } from '../lib/projects'

const { t } = useI18n()
const { workspace, openLayout } = inject(WS_VIEW)!
const { sets, suggestion, saveSuggestion, dismissSuggestion, remove, pickLayout } = useProjectSets()

const git = ref<Record<string, GitSummary | null>>({})
const layouts = ref<Record<string, SavedLayout[]>>({})
const opening = ref<string | null>(null)

const STATE_ICON: Record<GitChipState, typeof Check> = { clean: Check, dirty: FilePen, behind: ArrowDown }
const STATE_CLASS: Record<GitChipState, string> = { clean: 'text-st-done', dirty: 'text-st-waiting', behind: 'text-ink-muted' }

const roots = computed(() => [...new Set(sets.value.flatMap((s) => s.items.map((i) => i.root)))])

async function load(root: string): Promise<void> {
  const key = dirKey(root)
  if (hasChanges) {
    const res = await changesStatus(root)
    git.value = { ...git.value, [key]: res.ok ? { branch: res.branch, changed: res.entries.length, ahead: res.ahead, behind: res.behind } : null }
  }
  if (hasLayouts) layouts.value = { ...layouts.value, [key]: await listLayouts(root).catch(() => []) }
}

function refresh(): void {
  for (const root of roots.value) void load(root)
}

onMounted(refresh)
watch(() => roots.value.join('|'), refresh)

const gitOf = (root: string): GitSummary | null | undefined => git.value[dirKey(root)]
const layoutsOf = (root: string): SavedLayout[] => layouts.value[dirKey(root)] ?? []

function stateText(g: GitSummary): string {
  const s = gitState(g)
  if (s === 'dirty') return t('projectSets.state.dirty', { n: g.changed }, g.changed)
  if (s === 'behind') return t('projectSets.state.behind', { n: g.behind }, g.behind)
  return t('projectSets.state.clean')
}

async function openSet(set: ProjectSet): Promise<void> {
  if (opening.value) return
  opening.value = set.id
  try {
    for (const item of set.items) {
      const list = hasLayouts ? await listLayouts(item.root).catch(() => []) : []
      const plan = planItem(item, list)
      const layout = plan.kind === 'layout' ? list.find((l) => l.id === plan.layoutId) : undefined
      if (layout) openLayout(layout)
      else workspace.launch(workspace.preset, item.root, undefined, { tab: true })
    }
  } finally {
    opening.value = null
  }
}

function onLayout(set: ProjectSet, root: string, e: Event): void {
  const v = (e.target as HTMLSelectElement).value
  pickLayout(set.id, root, v || undefined)
}
</script>

<template>
  <section v-if="sets.length || suggestion" class="flex flex-col gap-2" :aria-label="t('projectSets.title')" data-project-sets>
    <div v-if="suggestion" class="flex flex-col gap-2 rounded-control bg-surface p-3 shadow-card" role="status" data-project-set-suggest>
      <div class="flex items-start gap-3">
        <Layers :size="18" class="mt-0.5 shrink-0 text-accent-ink" aria-hidden="true" />
        <div class="min-w-0 flex-1">
          <p class="text-sm font-semibold text-ink">{{ t('projectSets.suggest.title') }}</p>
          <p class="text-xs text-ink-muted">{{ t('projectSets.suggest.body', { a: folderName(suggestion.a), b: folderName(suggestion.b), n: suggestion.days }, suggestion.days) }}</p>
        </div>
      </div>
      <div class="flex justify-end gap-2">
        <button type="button" class="ccm-btn" data-project-set-dismiss @click="dismissSuggestion()">{{ t('projectSets.suggest.dismiss') }}</button>
        <button type="button" class="ccm-btn ccm-btn-primary" data-project-set-save @click="saveSuggestion()">{{ t('projectSets.suggest.save') }}</button>
      </div>
    </div>

    <article v-for="set in sets" :key="set.id" class="flex flex-col gap-2 rounded-control bg-surface p-3 shadow-card" :aria-label="set.name" data-project-set>
      <header class="flex items-center gap-2">
        <Layers :size="16" class="shrink-0 text-accent-ink" aria-hidden="true" />
        <h3 class="min-w-0 flex-1 truncate text-sm font-semibold text-ink" :title="set.name">{{ set.name }}</h3>
        <button type="button" class="ccm-btn ccm-btn-primary shrink-0 gap-1" :disabled="!!opening" data-project-set-open @click="openSet(set)">
          <Play :size="13" aria-hidden="true" />{{ t('projectSets.open') }}
        </button>
        <button type="button" class="ccm-btn-plain min-h-6 min-w-6 shrink-0 px-1" :title="t('projectSets.remove')" :aria-label="t('projectSets.remove')" data-project-set-remove @click="remove(set.id)">
          <Trash2 :size="13" aria-hidden="true" />
        </button>
      </header>
      <ul class="flex flex-col gap-1">
        <li v-for="item in set.items" :key="item.root" class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1 text-xs" data-project-set-item>
          <FolderGit2 :size="13" class="shrink-0 text-ink-faint" aria-hidden="true" />
          <span class="min-w-0 max-w-[40%] truncate font-medium text-ink" :title="item.root">{{ folderName(item.root) }}</span>
          <template v-if="gitOf(item.root)">
            <span class="min-w-0 truncate text-ink-muted" data-project-set-branch>{{ gitOf(item.root)!.branch ?? t('projectSets.detached') }}</span>
            <span class="flex shrink-0 items-center gap-1" :class="STATE_CLASS[gitState(gitOf(item.root)!)]" data-project-set-state>
              <component :is="STATE_ICON[gitState(gitOf(item.root)!)]" :size="12" aria-hidden="true" />{{ stateText(gitOf(item.root)!) }}
            </span>
          </template>
          <span v-else-if="gitOf(item.root) === null" class="text-ink-faint">{{ t('projectSets.noGit') }}</span>
          <select
            v-if="layoutsOf(item.root).length"
            class="ccm-field ml-auto h-6 w-auto max-w-[45%] cursor-pointer text-2xs"
            :value="item.layoutId ?? ''"
            :aria-label="t('projectSets.layout', { name: folderName(item.root) })"
            data-project-set-layout
            @change="onLayout(set, item.root, $event)"
          >
            <option value="">{{ t('projectSets.layoutDefault') }}</option>
            <option v-for="l in layoutsOf(item.root)" :key="l.id" :value="l.id">{{ l.name }}</option>
          </select>
        </li>
      </ul>
    </article>
    <p class="sr-only" aria-live="polite">{{ opening ? t('projectSets.opening') : '' }}</p>
  </section>
</template>
