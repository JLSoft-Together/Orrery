import { computed, watch } from 'vue'
import { REMOTE_SUMMARY_DEBOUNCE_MS, type RemoteInbox, type RemoteWorkspaceSnapshot } from '@ccm/shared'
import { remotePublish } from '../lib/remote'
import { buildSummary, summaryHash, type RemotePaneFacts } from '../lib/remoteSummary'
import { remoteMenuOf } from '../lib/remoteMenu'
import { isSnoozed } from '../../next/lib/railSnooze'
import { useInboxStore } from '@features/click-menu'
import { useMenuQueueStore } from '@features/click-menu'
import { useRemoteStore } from '../stores/remote'
import { isTerm, useWorkspaceStore, type Pane } from '../../workspace/stores/workspace'
import { handleOrrery, hasOrrery } from '../../../core/composables/useOrreryApi'
import { installRemoteAwake } from './useRemoteAwake'
import { usePaneInfo } from '../../workspace/composables/usePaneInfo'

let installed = false
export const REMOTE_PUBLISH_RETRY_MS = 1000
export const REMOTE_PUBLISH_RETRIES = 5

export function installRemoteSummary(): void {
  if (installed) return
  installed = true
  installRemoteAwake()
  const workspace = useWorkspaceStore()
  const remote = useRemoteStore()
  const info = usePaneInfo()
  const inbox = useInboxStore()
  const menus = useMenuQueueStore()
  const inboxByPane = computed(() => {
    const out = new Map<string, RemoteInbox>()
    for (const i of inbox.items) {
      if (!i.paneKey || out.has(i.paneKey)) continue
      out.set(i.paneKey, { reason: i.reason, ...(i.since ? { since: i.since } : {}), ...(i.file ? { file: i.file } : {}), ...(i.peer ? { peer: i.peer } : {}) })
    }
    return out
  })

  let rev = Math.floor(Date.now() / 1000)
  let lastHash = ''
  let timer: ReturnType<typeof setTimeout> | null = null

  const facts = (pane: Pane): RemotePaneFacts => {
    const session = info.sessionOf(pane)
    const rail = isTerm(pane) ? (info.railStateOf(pane) ?? 'idle') : 'idle'
    return {
      title: info.titleOf(pane),
      rail,
      busy: info.isBusy(pane),
      subagents: info.subagentsOf(pane),
      waitingFor: session?.status === 'waiting' ? session.waitingFor : undefined,
      branch: session?.gitBranch ?? undefined,
    }
  }

  const build = (at: number): RemoteWorkspaceSnapshot => buildSummary({ tabs: workspace.tabs, panes: workspace.panes, closedCount: workspace.closedStack.length, facts, inbox: (p) => inboxByPane.value.get(p.key), menu: (p) => remoteMenuOf(menus.entryOf(p.key)), snoozed: (p) => isSnoozed(p.key) }, at)

  const hashed = computed(() => (remote.connected > 0 ? summaryHash(build(0)) : ''))

  function current(): RemoteWorkspaceSnapshot {
    const snap = build(rev)
    const hash = summaryHash(snap)
    if (hash !== lastHash) {
      lastHash = hash
      snap.rev = ++rev
    }
    return snap
  }

  let retries = 0

  function schedule(ms: number): void {
    if (!timer) timer = setTimeout(() => void publish(), ms)
  }

  async function publish(): Promise<void> {
    timer = null
    if (remote.connected === 0) return
    if (!hashed.value || hashed.value === lastHash) return
    if (await remotePublish(current())) {
      retries = 0
      return
    }
    lastHash = ''
    if (retries >= REMOTE_PUBLISH_RETRIES) return
    retries += 1
    schedule(REMOTE_PUBLISH_RETRY_MS)
  }

  watch(hashed, (hash) => {
    if (!hash) {
      if (timer) clearTimeout(timer)
      timer = null
      return
    }
    schedule(REMOTE_SUMMARY_DEBOUNCE_MS)
  })

  watch(
    () => remote.connected,
    (now, before) => {
      if (now <= (before ?? 0)) return
      lastHash = ''
      retries = 0
      schedule(REMOTE_SUMMARY_DEBOUNCE_MS)
    },
  )

  if (hasOrrery()) handleOrrery('remote.summary.get', () => current())
}
