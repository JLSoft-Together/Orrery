import { defineStore } from 'pinia'
import { ref, watch } from 'vue'
import { COUNT_KEY, followActive, MODE_KEY, openBeside, PAIR_KEY, parseCount, parseMode, parsePair, sidePick, type StageCount, type StagePair, type WsMode } from '../lib/stage'
import { useWorkspaceStore } from './workspace'

function read(store: Storage | undefined, key: string): string | null {
  try {
    return store?.getItem(key) ?? null
  } catch {
    return null
  }
}

function write(store: Storage | undefined, key: string, value: string): void {
  try {
    store?.setItem(key, value)
  } catch {
    return
  }
}

const local = (): Storage | undefined => (typeof localStorage === 'undefined' ? undefined : localStorage)
const session = (): Storage | undefined => (typeof sessionStorage === 'undefined' ? undefined : sessionStorage)

export const useStageStore = defineStore('workspaceStage', () => {
  const workspace = useWorkspaceStore()
  const mode = ref<WsMode>(parseMode(read(local(), MODE_KEY)))
  const count = ref<StageCount>(parseCount(read(local(), COUNT_KEY)))
  const pair = ref<StagePair>(parsePair(read(session(), PAIR_KEY)))

  watch(mode, (m) => write(local(), MODE_KEY, m))
  watch(count, (n) => write(local(), COUNT_KEY, String(n)))
  watch(pair, (p) => write(session(), PAIR_KEY, JSON.stringify(p)), { deep: true })
  watch(
    () => workspace.activeKey,
    (key) => {
      if (mode.value === 'stage') pair.value = followActive(pair.value, key)
    },
    { immediate: true, flush: 'sync' },
  )

  watch(
    () => workspace.panes.map((p) => p.key).join(','),
    () => {
      const { left, right } = pair.value
      const nl = left && !live(left) ? null : left
      const nr = right && !live(right) ? null : right
      if (nl !== left || nr !== right) pair.value = { left: nl, right: nr }
    },
  )

  const recent = (key: string): number => workspace.panes.find((p) => p.key === key)?.focusedAt ?? 0
  const live = (key: string | null): boolean => !!key && workspace.panes.some((p) => p.key === key)

  function setMode(next: WsMode): void {
    mode.value = next
    if (next === 'stage') pair.value = followActive(pair.value, workspace.activeKey)
  }

  function setCount(next: StageCount): void {
    mode.value = 'stage'
    count.value = next
    if (next !== 2) return
    const left = workspace.activeKey ?? pair.value.left
    if (live(pair.value.right) && pair.value.right !== left) return
    const keys = workspace.panes.map((p) => p.key)
    pair.value = { left, right: sidePick(keys, left, recent) }
  }

  function openSide(key: string): void {
    if (!live(key)) return
    mode.value = 'stage'
    count.value = 2
    pair.value = openBeside(pair.value, key, workspace.activeKey)
    if (pair.value.left && workspace.activeKey !== pair.value.left && workspace.activeKey !== key) workspace.activate(pair.value.left)
  }

  return { mode, count, pair, setMode, setCount, openSide }
})
