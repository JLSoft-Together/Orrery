import { defineStore } from 'pinia'
import { computed, ref, watch } from 'vue'
import { now } from '../../../core/lib/format'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { cleanQuestion } from '../../notify/trayWaiting'
import { folderName } from '../../rail/lib/sidebarRows'
import { useWorkspaceStore, workCwd } from '../../workspace/stores/workspace'
import { accrueWait, dayKey, dayTotals, oldestWait, parseWaitDays, WAIT_DAYS_KEY, WAIT_OPEN_KEY, waitQueue, type WaitDays, type WaitRow } from '../lib/waitQueue'
import { useInboxStore } from './inbox'

const ACCRUE_MS = 10_000

function readDays(): WaitDays {
  try {
    return parseWaitDays(JSON.parse(localStorage.getItem(WAIT_DAYS_KEY) ?? '{}'), Date.now())
  } catch {
    return {}
  }
}

function readOpen(): boolean {
  try {
    return localStorage.getItem(WAIT_OPEN_KEY) === '1'
  } catch {
    return false
  }
}

export const useWaitQueueStore = defineStore('waitQueue', () => {
  const inbox = useInboxStore()
  const terminals = useTerminalsStore()
  const workspace = useWorkspaceStore()
  const open = ref(readOpen())
  const days = ref<WaitDays>(readDays())

  const rows = computed<WaitRow[]>(() =>
    waitQueue(inbox.items, (item) => {
      const x = item.terminalId ? terminals.byId[item.terminalId] : undefined
      const pane = item.paneKey ? workspace.panes.find((p) => p.key === item.paneKey) : undefined
      if (!x && !pane) return null
      const cwd = x?.cwd ?? (pane ? workCwd(pane) : undefined)
      return { project: cwd ? folderName(cwd) : '', question: item.question ? cleanQuestion(item.question) : cleanQuestion(x?.waitingFor) }
    }),
  )
  const today = computed(() => dayTotals(days.value, dayKey(now.value)))

  function setOpen(v: boolean): void {
    open.value = v
  }

  function toggle(): void {
    open.value = !open.value
  }

  function oldest(): WaitRow | null {
    return oldestWait(rows.value)
  }

  function goOldest(): WaitRow | null {
    const row = oldest()
    if (row) inbox.reveal(row.item)
    return row
  }

  let prevAt = Date.now()
  watch(
    () => Math.floor(now.value / ACCRUE_MS),
    () => {
      const at = now.value
      const next = accrueWait(days.value, prevAt, at, rows.value.map((r) => r.project))
      prevAt = at
      if (next === days.value) return
      days.value = next
      try {
        localStorage.setItem(WAIT_DAYS_KEY, JSON.stringify(next))
      } catch {
        return
      }
    },
  )

  watch(open, (v) => {
    try {
      if (v) localStorage.setItem(WAIT_OPEN_KEY, '1')
      else localStorage.removeItem(WAIT_OPEN_KEY)
    } catch {
      return
    }
  })

  return { open, rows, today, setOpen, toggle, oldest, goOldest }
})
