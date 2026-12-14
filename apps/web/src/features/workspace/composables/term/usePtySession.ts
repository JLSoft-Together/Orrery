import { onBeforeUnmount, ref, watch, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { PtyServerMessage, TerminalStatus } from '@ccm/shared'
import { hasDeepSeek, presetEnabled } from '../../../../core/lib/desktop'
import { stripControlChars } from '@features/prompts'
import { useRemoteStore } from '@features/remote'
import { spawnQueue, type SpawnTicket } from '../../../agent-tools/lib/spawnQueue'
import { useCompact } from '../../../agent-tools/composables/useCompact'
import { BOOT_MAX_MS, bootDone, shouldBoot } from '../../lib/paneBoot'
import { PtyConnection, type PtyStart } from '../../lib/ptyClient'
import { bufferLines } from '../../lib/terminalProblems'
import type { HiddenOutput } from '../../lib/termBuffer'
import { useSleepStore } from '../../stores/sleep'
import { presetOf, reopenAs, resumeIdOf, useWorkspaceStore } from '../../stores/workspace'
import { useSettingsStore } from '../../../../core/stores/settings'
import type { TermHandles, TermPaneProps } from './types'

type ReadyMessage = Extract<PtyServerMessage, { t: 'ready' }>
type CmdMessage = Extract<PtyServerMessage, { t: 'cmd' }>

export interface PtyHooks {
  output: HiddenOutput
  queued: Ref<boolean>
  status: () => TerminalStatus | undefined
  menuShown: () => boolean
  menuBusy: () => boolean
  menuSchedule: () => void
  idle: () => Promise<void>
  ready: (msg: ReadyMessage) => void
  resetMarks: () => void
  feed: (bytes: Uint8Array) => void
  resetDev: () => void
  clearLinks: () => void
  onCmd: (msg: CmdMessage) => void
}

const TOUCH_MS = 5000
const PENDING_GRACE_MS = 4000
const PREFILL_FALLBACK_MS = 20_000
const SUBMIT_DELAY_MS = 200

export function usePtySession(props: TermPaneProps, h: TermHandles, o: PtyHooks) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  const remote = useRemoteStore()
  const settings = useSettingsStore()
  const compactFlow = useCompact()
  const sleep = useSleepStore()
  const connected = ref(false)
  let restoredOnMount = false
  let ticket: SpawnTicket | null = null
  const queued = o.queued

  // The sidebar age needs 'recently active', not every chunk: one store write per pane every few seconds at most.
  let touchedAt = 0
  const booting = ref(false)
  const bootMs = ref(0)
  let bootTimer: ReturnType<typeof setInterval> | null = null
  let bootFrame = 0
  function stopBoot(): void {
    booting.value = false
    if (bootTimer) clearInterval(bootTimer)
    bootTimer = null
    if (bootFrame) cancelAnimationFrame(bootFrame)
    bootFrame = 0
  }
  function checkBoot(): void {
    if (!booting.value || bootFrame) return
    bootFrame = requestAnimationFrame(() => {
      bootFrame = 0
      if (h.term && bootDone(bufferLines(h.term.buffer.active, 200))) stopBoot()
    })
  }
  function startBoot(): void {
    stopBoot()
    booting.value = true
    bootMs.value = 0
    const at = Date.now()
    bootTimer = setInterval(() => {
      bootMs.value = Date.now() - at
      if (bootMs.value >= BOOT_MAX_MS) stopBoot()
      else checkBoot()
    }, 500)
  }
  onBeforeUnmount(stopBoot)

  function touch(): void {
    const at = Date.now()
    if (at - touchedAt < TOUCH_MS) return
    touchedAt = at
    workspace.touch(props.pane.key, at)
  }

  let reportedCwd: string | null = null

  /** The host validates (real, existing folder) and answers with `cwd`; each prompt repeats it, so send changes only. */
  function onShellCwd(dir: string | null): void {
    sendPending()
    if (!dir || dir === reportedCwd) return
    reportedCwd = dir
    h.conn?.reportCwd(dir)
  }

  // Typed at the first prompt (its cwd report), or after a grace period for shells without the prompt hook.
  let pendingTimer: ReturnType<typeof setTimeout> | null = null
  function sendPending(): void {
    if (pendingTimer) clearTimeout(pendingTimer)
    pendingTimer = null
    const cmd = props.pane.pendingCommand
    if (!cmd || !h.conn?.isOpen || props.pane.state !== 'running') return
    const typeOnly = props.pane.pendingTypeOnly === true
    workspace.update(props.pane.key, { pendingCommand: undefined, pendingTypeOnly: undefined, ...(typeOnly ? {} : { ranCommand: true }) })
    h.conn.write(typeOnly ? cmd : `${cmd}\r`)
  }

  let prefillTimer: ReturnType<typeof setTimeout> | null = null
  let prefillLate = false
  let prefilling = false

  function stopPrefill(): void {
    if (prefillTimer) clearTimeout(prefillTimer)
    prefillTimer = null
  }

  function armPrefill(): void {
    stopPrefill()
    prefillLate = false
    prefillTimer = setTimeout(() => {
      prefillTimer = null
      prefillLate = true
      void sendPrefill()
    }, PREFILL_FALLBACK_MS)
    void sendPrefill()
  }

  function prefillReady(): boolean {
    const status = o.status()
    if (props.pane.prefillWaiting) return status === 'waiting' && !o.menuShown() && !o.menuBusy()
    return status === 'idle' || (props.pane.prefillNow === true && status === 'working') || (prefillLate && status !== 'working' && status !== 'waiting')
  }

  // term.paste() re-enters onData; the Compact flow must not read its own prefill as the owner typing.
  let selfInput = false

  async function sendPrefill(): Promise<void> {
    if (prefilling || !props.pane.prefill || props.pane.state !== 'running' || !prefillReady()) return
    prefilling = true
    await o.idle()
    prefilling = false
    const text = stripControlChars(props.pane.prefill ?? '')
    const submit = props.pane.prefillSubmit
    const term = h.term
    const conn = h.conn
    if (!text || !term || !conn?.isOpen || props.pane.state !== 'running' || !prefillReady()) return
    stopPrefill()
    workspace.update(props.pane.key, { prefill: undefined, prefillSubmit: undefined, prefillNow: undefined, prefillWaiting: undefined, prefillAuto: undefined })
    if (text.startsWith('/') && !text.includes('\n')) conn.write(text)
    else {
      selfInput = true
      term.paste(term.modes.bracketedPasteMode ? text : text.replace(/\s*\n\s*/g, ' '))
      selfInput = false
    }
    if (submit)
      setTimeout(() => {
        if (h.conn?.isOpen && props.pane.state === 'running') h.conn.write('\r')
      }, SUBMIT_DELAY_MS)
  }

  function onInput(data: string): void {
    h.conn?.write(data)
    touch()
    if (!selfInput && !data.startsWith('\x1b') && (props.pane.compact?.auto || props.pane.prefillAuto)) compactFlow.stopAuto(props.pane.key)
    if (presetOf(props.pane) === 'shell' && !props.pane.ranCommand && data.includes('\r')) workspace.update(props.pane.key, { ranCommand: true })
  }

  function claimInput(): void {
    if (h.conn?.claimIfNeeded()) remote.setSized(props.pane.key, false)
  }

  onBeforeUnmount(() => remote.setSized(props.pane.key, false))

  function onMessage(msg: PtyServerMessage): void {
    const key = props.pane.key
    switch (msg.t) {
      case 'ready':
        // Only folders the user picked go to the recent list; the home default is always one click away.
        if (props.pane.cwd && !msg.replay) workspace.remember(msg.cwd)
        workspace.update(key, { sessionId: msg.id, pid: msg.pid || undefined, cwd: msg.cwd, state: 'running', error: undefined })
        o.ready(msg)
        ticket?.release()
        if (h.term) h.conn?.resize(h.term.cols, h.term.rows)
        if (props.pane.pendingCommand && !msg.replay) pendingTimer = setTimeout(sendPending, PENDING_GRACE_MS)
        if (!msg.replay && props.pane.openTicket) workspace.update(key, { openTicket: undefined })
        if (props.pane.prefill && (!msg.replay || !prefillTimer)) armPrefill()
        connected.value = true
        workspace.deliverDeferred(key)
        if (props.visible && props.focused) h.term?.focus()
        break
      case 'pid':
        workspace.update(key, { pid: msg.pid })
        break
      case 'resized':
        remote.setSized(key, true)
        break
      case 'branch':
        workspace.update(key, { branch: msg.branch ?? undefined })
        break
      case 'cwd':
        if (msg.cwd) workspace.update(key, { liveCwd: msg.cwd })
        break
      case 'cmd':
        o.onCmd(msg)
        break
      case 'exit':
        stopBoot()
        o.resetDev()
        ticket?.release(false)
        workspace.update(key, { state: 'exited', exitCode: msg.code })
        break
      case 'gone':
        stopBoot()
        // A new app run has a new PTY host: a pane restored from a previous run has nothing to attach to.
        if (restoredOnMount) workspace.remove(key)
        else workspace.update(key, { state: 'gone', error: t('workspace.state.gone') })
        break
      case 'error':
        stopBoot()
        ticket?.release(false)
        if (msg.message === 'cwd' && props.pane.cwd) workspace.forget(props.pane.cwd)
        workspace.update(key, { state: 'error', error: t(`workspace.error.${msg.message}`) })
        break
    }
  }

  async function connect(start: PtyStart): Promise<void> {
    const own = ticket
    connected.value = false
    h.conn?.close()
    o.output.clear()
    if (shouldBoot(start)) startBoot()
    else stopBoot()
    const conn = new PtyConnection({
      onOutput: (bytes) => {
        o.output.push(bytes)
        touch()
        o.feed(bytes)
        checkBoot()
      },
      onMessage,
      onClose: () => {
        connected.value = false
        stopBoot()
        own?.release(false)
        if (props.pane.state === 'running' || props.pane.state === 'starting')
          workspace.update(props.pane.key, { state: 'error', error: t('workspace.state.disconnected') })
      },
    })
    h.conn = conn
    try {
      await conn.open(start, h.term?.cols ?? 80, h.term?.rows ?? 24)
    } catch {
      own?.release(false)
      workspace.update(props.pane.key, { state: 'error', error: t('workspace.state.unavailable') })
    }
  }

  function killSession(): void {
    const id = props.pane.sessionId
    if (h.conn?.isOpen) h.conn.kill()
    else if (id) void PtyConnection.killById(id)
  }

  function restart(keepSession = false): void {
    const kept = keepSession && props.pane.preset === 'claude' ? resumeIdOf(props.pane) : undefined
    killSession()
    restoredOnMount = false
    o.resetMarks()
    o.output.clear()
    h.term?.reset()
    o.resetDev()
    o.clearLinks()
    reportedCwd = null
    // A new conversation: reusing the last minted id would hit claude's 'session id already in use' if that one ran.
    // A shell running claude / codex by hand restarts as that agent (resumed once it took a turn), else stays a shell.
    const again = props.pane.preset === 'shell' ? reopenAs(props.pane) : null
    const asAgent = again && again.preset !== 'shell' ? { preset: again.preset, cwd: again.cwd, resume: again.resume, agentSessionId: again.resume } : null
    const next = kept ? { ...props.pane, resume: kept } : (asAgent ?? props.pane)
    const minted = next.preset === 'claude' && !next.resume && !props.pane.openTicket ? crypto.randomUUID() : undefined
    const keep = kept ? { resume: kept, agentSessionId: kept, mintedSession: undefined } : {}
    workspace.update(props.pane.key, { ...asAgent, ...keep, state: 'starting', sessionId: undefined, pid: undefined, terminalId: undefined, agent: undefined, branch: undefined, liveCwd: undefined, exitCode: undefined, error: undefined, ranCommand: undefined, untouchedSession: undefined, ...(minted ? { agentSessionId: minted, mintedSession: minted } : {}) })
    void spawn()
  }

  async function spawn(): Promise<void> {
    ticket?.release(false)
    if (!presetEnabled(props.pane.preset, hasDeepSeek)) {
      workspace.update(props.pane.key, { state: 'error', error: t('workspace.error.preset') })
      return
    }
    const mine = spawnQueue.enter(props.visible)
    ticket = mine
    queued.value = true
    const ok = await mine.started
    if (ticket !== mine) return
    queued.value = false
    if (!ok) return
    const start = spawnStart()
    settleFork()
    void connect(start)
  }

  function settleFork(): void {
    if (!props.pane.fork) return
    const minted = props.pane.mintedSession
    workspace.update(props.pane.key, { fork: undefined, sessionName: undefined, resume: undefined, agentSessionId: minted })
  }

  function spawnStart(): PtyStart {
    const shell = props.pane.preset === 'shell'
    return { spawn: { preset: props.pane.preset, cwd: props.pane.cwd, resume: props.pane.resume, open: props.pane.openTicket, session: props.pane.mintedSession, integrate: shell && settings.shellIntegration, shim: shell && settings.agentShim, launch: props.pane.launch, ...(!shell && props.pane.fork ? { fork: true } : {}), ...(!shell && props.pane.sessionName ? { name: props.pane.sessionName } : {}), ...(!shell && props.pane.account ? { account: props.pane.account } : {}) } }
  }

  function wake(): void {
    workspace.wake([props.pane.key])
    h.term?.focus()
  }

  function reconnect(): void {
    if (!props.pane.sessionId) return restart()
    restoredOnMount = false
    o.resetMarks()
    o.output.clear()
    h.term?.reset()
    workspace.update(props.pane.key, { state: 'starting', error: undefined })
    void connect({ attach: props.pane.sessionId })
  }

  function start(): void {
    restoredOnMount = !!props.pane.sessionId
    if (props.pane.state === 'parked') return
    if (props.pane.sessionId) void connect({ attach: props.pane.sessionId })
    else void spawn()
  }

  function promote(): void {
    ticket?.promote()
  }

  function stopTimers(): void {
    if (pendingTimer) clearTimeout(pendingTimer)
    ticket?.release(false)
    stopPrefill()
  }

  watch(
    () => props.pane.state,
    (state, was) => {
      if (was === 'parked' && state === 'starting' && !h.conn) void spawn()
    },
  )

  watch(
    () => workspace.restartRequest,
    (req) => {
      if (!req || req.paneKey !== props.pane.key || props.pane.state !== 'running') return
      restart(true)
    },
  )

  watch(
    () => [props.pane.prefill, props.pane.state, o.status(), o.menuShown(), o.menuBusy()] as const,
    () => void sendPrefill(),
  )

  watch(
    () => [props.pane.typeKeys, o.menuBusy(), connected.value] as const,
    ([keys, menuBusy]) => {
      if (!keys || menuBusy || !h.conn?.isOpen || props.pane.state !== 'running') return
      h.conn.write(keys)
      workspace.update(props.pane.key, { typeKeys: undefined })
      o.menuSchedule()
    },
    { immediate: true },
  )

  watch(
    () => props.pane.state,
    (state) => {
      if (state !== 'exited' && state !== 'error' && state !== 'gone') return
      stopPrefill()
      sleep.dropDeferred(props.pane.key)
      if (props.pane.prefill || props.pane.openTicket) workspace.update(props.pane.key, { prefill: undefined, openTicket: undefined })
    },
  )

  return { queued, booting, bootMs, onShellCwd, onInput, claimInput, killSession, restart, reconnect, wake, start, promote, stopTimers }
}
