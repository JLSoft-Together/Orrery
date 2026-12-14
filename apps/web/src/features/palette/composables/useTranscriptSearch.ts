import { computed, onBeforeUnmount, ref, shallowRef, watch, type Ref } from 'vue'
import type { TranscriptSearchState, TranscriptSession } from '@ccm/shared'
import { useConnectionStore } from '../../../app/stores/connection'
import { registerEventHandler } from '../../../core/stores/connectionEvents'
import { groupTranscript, parseSessions, TRANSCRIPT_DEBOUNCE_MS, TRANSCRIPT_MIN_CHARS } from '../lib/transcriptSearch'

export type TranscriptStatus = 'idle' | 'short' | 'searching' | 'offline' | TranscriptSearchState

type Obj = Record<string, unknown>
const isObj = (v: unknown): v is Obj => !!v && typeof v === 'object'
const count = (v: unknown): number => (typeof v === 'number' && Number.isFinite(v) && v >= 0 ? Math.floor(v) : 0)
const STATES: readonly TranscriptSearchState[] = ['done', 'capped', 'timeout', 'cancelled', 'failed']

export function useTranscriptSearch(query: Ref<string | null>) {
  const connection = useConnectionStore()
  const sessions = shallowRef<TranscriptSession[]>([])
  const status = ref<TranscriptStatus>('idle')
  const filesDone = ref(0)
  const filesTotal = ref(0)
  let searchId: string | null = null
  let timer: ReturnType<typeof setTimeout> | undefined

  function stop(): void {
    if (timer) clearTimeout(timer)
    timer = undefined
    if (searchId && status.value === 'searching') connection.cancelTranscriptSearch(searchId)
    searchId = null
  }

  function reset(next: TranscriptStatus): void {
    stop()
    sessions.value = []
    filesDone.value = 0
    filesTotal.value = 0
    status.value = next
  }

  function start(q: string): void {
    timer = undefined
    const id = Math.random().toString(36).slice(2) + Date.now().toString(36)
    if (!connection.searchTranscripts(id, q)) {
      status.value = 'offline'
      return
    }
    searchId = id
  }

  const offProgress = registerEventHandler('transcriptSearch.progress', (p) => {
    if (!isObj(p) || p.searchId !== searchId) return
    filesDone.value = count(p.filesDone)
    filesTotal.value = count(p.filesTotal)
    const got = parseSessions(p.sessions)
    if (got.length) sessions.value = [...sessions.value, ...got]
  })
  const offDone = registerEventHandler('transcriptSearch.done', (p) => {
    if (!isObj(p) || p.searchId !== searchId) return
    filesDone.value = count(p.filesDone)
    filesTotal.value = count(p.filesTotal)
    status.value = STATES.find((s) => s === p.state) ?? 'failed'
    searchId = null
  })

  watch(
    query,
    (q) => {
      if (q === null || q === '') return reset('idle')
      if (q.length < TRANSCRIPT_MIN_CHARS) return reset('short')
      reset('searching')
      timer = setTimeout(() => start(q), TRANSCRIPT_DEBOUNCE_MS)
    },
    { immediate: true },
  )

  watch(
    () => connection.state,
    (s) => {
      if (s !== 'connected' && status.value === 'searching') {
        stop()
        status.value = 'offline'
      }
    },
  )

  onBeforeUnmount(() => {
    stop()
    offProgress()
    offDone()
  })

  const grouped = computed(() => groupTranscript(sessions.value))
  return { sessions, status, filesDone, filesTotal, grouped, rows: computed(() => grouped.value.rows) }
}
