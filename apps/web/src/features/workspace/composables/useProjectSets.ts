import { computed, ref, watch } from 'vue'
import { projectOf } from '../../rail/lib/sidebarRows'
import { isTerm, useWorkspaceStore } from '../stores/workspace'
import {
  addSet,
  cleanSets,
  DAYS_KEY,
  dayOf,
  DISMISS_KEY,
  pairKey,
  recordDay,
  removeSet,
  SETS_KEY,
  setLayout,
  suggestedName,
  suggestPairs,
  type ProjectDays,
  type ProjectSet,
} from '../lib/projectSets'
import { useProjectRoots } from './useProjectRoots'

function read<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key)
    return raw ? (JSON.parse(raw) as T) : fallback
  } catch {
    return fallback
  }
}

function write(key: string, value: unknown): void {
  try {
    localStorage.setItem(key, JSON.stringify(value))
  } catch {
    return
  }
}

const sets = ref<ProjectSet[]>(cleanSets(read<unknown>(SETS_KEY, [])))
const storedDismissed = read<unknown>(DISMISS_KEY, [])
const dismissed = ref<string[]>(Array.isArray(storedDismissed) ? storedDismissed.filter((k): k is string => typeof k === 'string').slice(-50) : [])
const storedDays = read<unknown>(DAYS_KEY, {})
const days = ref<ProjectDays>(storedDays && typeof storedDays === 'object' && !Array.isArray(storedDays) ? (storedDays as ProjectDays) : {})

watch(sets, (v) => write(SETS_KEY, v), { deep: true })
watch(dismissed, (v) => write(DISMISS_KEY, v), { deep: true })
watch(days, (v) => write(DAYS_KEY, v))

const suggestion = computed(() => suggestPairs(days.value, sets.value, dismissed.value)[0] ?? null)

export function useProjectSets() {
  function saveSuggestion(): void {
    const s = suggestion.value
    if (!s) return
    const next = addSet(sets.value, { name: suggestedName([s.a, s.b]), items: [{ root: s.a }, { root: s.b }] }, new Date(), crypto.randomUUID())
    if (next) sets.value = next
  }

  function dismissSuggestion(): void {
    const s = suggestion.value
    if (s) dismissed.value = [...dismissed.value, pairKey(s.a, s.b)].slice(-50)
  }

  return {
    sets,
    suggestion,
    saveSuggestion,
    dismissSuggestion,
    remove: (id: string) => (sets.value = removeSet(sets.value, id)),
    pickLayout: (id: string, root: string, layoutId: string | undefined) => (sets.value = setLayout(sets.value, id, root, layoutId)),
  }
}

export function useProjectSetTracker(): void {
  const workspace = useWorkspaceStore()
  const { resolve } = useProjectRoots()
  watch(
    () => workspace.panes.filter((p) => isTerm(p) && p.state === 'running' && p.cwd).map((p) => p.cwd as string),
    async (dirs) => {
      const roots: string[] = []
      for (const dir of new Set(dirs)) {
        const project = projectOf(await resolve(dir))
        if (project) roots.push(project)
      }
      const res = recordDay(days.value, dayOf(new Date()), roots)
      if (res.changed) days.value = res.days
    },
    { immediate: true },
  )
}
