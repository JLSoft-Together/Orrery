import { computed, type ComputedRef, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { PtyPreset } from '@ccm/shared'
import { shown } from '../../../../core/lib/shareMode'
import { duration, now } from '../../../../core/lib/format'
import { contextPctOf } from '../../../../core/lib/provider'
import { desktop } from '../../../../core/lib/desktop'
import { statusMeta } from '../../../../core/lib/status'
import { waitDisplay } from '../../../../core/lib/wait'
import { useAgentsStore } from '../../../../core/stores/agents'
import { useSettingsStore } from '../../../../core/stores/settings'
import { useTerminalsStore } from '../../../../core/stores/terminals'
import { useUiStore } from '../../../../core/stores/ui'
import { progressPct } from '../../../monitor/lib/agentStatus'
import { useAgentStatusStore } from '../../../monitor/stores/agentStatus'
import { folderName } from '../../../rail/lib/sidebarRows'
import { needsUser } from '../../../rail/lib/railModel'
import { useUiGenStore } from '../../../next/stores/uiGen'
import { useCompact } from '../../../agent-tools/composables/useCompact'
import { useTurnEditsStore } from '../../../agent-tools/stores/turnEdits'
import { useTurnChanges } from '@features/git'
import { meterState } from '../../lib/paneV93'
import { paneWaiting, processChip, STATE_BADGE, suggestCompact } from '../../lib/paneHead'
import { demotedKeys, pinnedShown, type HeadActionCtx } from '../../lib/paneHeadActions'
import { leaves } from '../../lib/splitLayout'
import { useWorkspaceStore } from '../../stores/workspace'
import { usePaneInfo, usePeerSweep } from '../usePaneInfo'
import { usePanePhone } from '../usePanePhone'
import type { TermPaneProps } from './types'

export interface TermHeadInputs {
  preset: ComputedRef<PtyPreset>
  isShell: ComputedRef<boolean>
  cwd: ComputedRef<string | undefined>
  queued: Ref<boolean>
  canAttach: ComputedRef<boolean>
  canChat: ComputedRef<boolean>
  headWidth: Ref<number | null>
}

const GAUGE_FROM_PCT = 70

export function useTermHead(props: TermPaneProps, o: TermHeadInputs) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  const settings = useSettingsStore()
  const uiGen = useUiGenStore()
  const isNext = computed(() => uiGen.isNext)
  const terminals = useTerminalsStore()
  const agents = useAgentsStore()
  const ui = useUiStore()
  const info = usePaneInfo()

  const procChip = computed(() => {
    const kind = processChip(props.pane.state)
    if (kind === 'parked') return { kind, label: t('workspace.rail.state.parked'), title: t('workspace.parked.hint'), status: 'stale', cls: 'bg-fill text-ink-muted' }
    if (kind === 'starting' && o.queued.value) return { kind, label: t('workspace.queued.label'), title: t('workspace.queued.hint'), status: null, cls: 'bg-fill text-ink-muted' }
    if (kind === 'starting') return { kind, label: t('workspace.rail.state.starting'), title: undefined, status: null, cls: 'bg-fill text-ink-muted' }
    if (kind === 'exited') {
      const meta = statusMeta('completed')
      return { kind, label: t('workspace.rail.state.ended'), title: t('workspace.state.exited', { code: props.pane.exitCode ?? 0 }), status: 'completed', cls: `${meta.text} ${meta.chip}` }
    }
    if (kind === 'error') {
      const text = props.pane.error ?? t('workspace.state.error')
      const meta = statusMeta('error')
      return { kind, label: text, title: text, status: 'error', cls: `${meta.text} ${meta.chip}` }
    }
    return null
  })

  const session = computed(() => {
    const term = props.pane.terminalId ? terminals.byId[props.pane.terminalId] : undefined
    return term && term.status !== 'stale' ? term : undefined
  })
  const mainAgent = computed(() => (session.value ? agents.mainOf(session.value.id) : undefined))
  const context = computed(() => {
    const a = mainAgent.value
    return a?.contextTokens && a.contextWindow ? { tokens: a.contextTokens, window: a.contextWindow, pct: contextPctOf(a) } : null
  })
  const branch = computed(() => session.value?.gitBranch || props.pane.branch)

  const ended = computed(() => props.pane.state === 'exited' || props.pane.state === 'error' || props.pane.state === 'gone')
  const parked = computed(() => props.pane.state === 'parked')
  const sessionChip = computed(() => {
    const s = session.value
    const state = info.railStateOf(props.pane)
    if (!s || !state || props.pane.state !== 'running') return null
    const badge = STATE_BADGE[state]
    return { state, badge, status: info.statusOf(props.pane) ?? s.status, label: info.stateText(props.pane) ?? '', subagents: info.subagentsOf(props.pane), meta: statusMeta(badge) }
  })
  const chipKey = computed(() => (sessionChip.value ? `s:${sessionChip.value.state}:${sessionChip.value.label}` : `p:${procChip.value?.kind ?? ''}:${procChip.value?.label ?? ''}`))

  const waiting = computed(() => paneWaiting(sessionChip.value?.state))
  const askText = computed(() => {
    if (!waiting.value) return ''
    const w = waitDisplay(session.value?.waitingFor, mainAgent.value?.currentTool, t)
    return w?.text ?? sessionChip.value?.label ?? ''
  })

  const agentStatus = useAgentStatusStore()
  const workflowStatus = computed(() => (o.isShell.value ? undefined : agentStatus.statusOf(props.pane.key)))
  const peer = computed(() => (props.pane.state === 'running' ? info.peerOf(props.pane) : null))
  const peerBadge = computed(() => !!sessionChip.value && (isNext.value || needsUser(sessionChip.value.state)))
  const workflowText = computed(() => {
    const w = workflowStatus.value
    if (!w) return ''
    const pct = progressPct(w)
    return pct === null ? w.phase : `${w.phase} ${pct}%`
  })
  const chipTitle = computed(() => {
    const label = sessionChip.value?.label ?? ''
    const extra = peerBadge.value ? [peer.value ? peerTip.value : coordinating.value?.label] : []
    if (isNext.value && workflowStatus.value) extra.push([workflowStatus.value.phase, workflowStatus.value.note].filter(Boolean).join(': '))
    return [label, ...extra].filter(Boolean).join('\n')
  })
  const coordinating = computed(() => (props.pane.state === 'running' ? info.coordinatingOf(props.pane) : null))
  const peerTip = computed(() => [...new Set([peer.value?.label ?? '', ...info.peerLines(props.pane), peer.value?.action ?? ''].filter(Boolean))].join('\n'))
  const peerAria = computed(() => (peer.value ? (peer.value.action ? t('peerWs.chipLabel', { text: peer.value.label, action: peer.value.action }) : peer.value.label) : ''))
  const peerSweep = usePeerSweep(() => peer.value)
  const hiddenNews = computed(() => {
    if (!props.zoomed || props.hiddenCount <= 0) return null
    const tab = workspace.tabOf(props.pane.key)
    return tab ? info.peerNewsOf(leaves(tab.root).filter((k) => k !== props.pane.key).map((k) => workspace.panes.find((p) => p.key === k))) : null
  })
  const hiddenLabel = computed(() =>
    [t('workspace.paneHead.hidden', { n: props.hiddenCount }, props.hiddenCount), hiddenNews.value?.label].filter(Boolean).join(', '),
  )

  const activity = computed(() => info.activityOf(props.pane))
  const activityText = computed(() => {
    const tool = activity.value?.tool
    if (!tool) return null
    const time = duration(activity.value?.since, props.visible ? now.value : Date.now())
    return time ? t('workspace.activity.tool', { tool, time }) : tool
  })
  const diff = computed(() => {
    const d = activity.value?.diff
    return d && d.files > 0 ? d : null
  })

  const compactFlow = useCompact()
  const compactSuggested = computed(() => props.pane.state === 'running' && !!context.value && suggestCompact(context.value.pct, compactFlow.stateOf(props.pane)))
  const compactPct = computed(() => Math.round(context.value?.pct ?? 0))
  const isClaude = computed(() => o.preset.value === 'claude')
  const orbitAgents = computed(() => (isClaude.value && props.pane.terminalId && session.value ? agents.byTerminal[props.pane.terminalId] : undefined))
  const meterOn = computed(() => !o.isShell.value && props.pane.state === 'running')
  const meterOver = computed(() => meterState(mainAgent.value?.contextTokens, settings.contextWarnTokens)?.tone === 'over')
  const gaugeShown = computed(() => !isNext.value || ((context.value?.pct ?? 0) >= GAUGE_FROM_PCT && !compactSuggested.value))
  const canMeterCompact = computed(() => compactFlow.stateOf(props.pane) === 'ready')

  const sessionTitle = computed(() => session.value?.alias || session.value?.title || '')
  const headTip = computed(() => shown([o.cwd.value, activityText.value, session.value ? sessionTitle.value : ''].filter(Boolean).join('\n')) || undefined)

  const compactStep = computed(() => {
    const flow = props.pane.compact
    if (!flow) return null
    return flow.step === 'compact' ? 'compact' : flow.missing ? 'missing' : 'writing'
  })
  const compactLabel = computed(() => (compactStep.value === 'compact' && props.pane.compact?.auto ? 'compactAuto' : compactStep.value))

  const canTools = computed(() => o.preset.value === 'claude' && !!desktop?.extProject && !!o.cwd.value && !ended.value)
  const turnChanges = useTurnChanges()
  const turnEdits = useTurnEditsStore()
  const turnCount = computed(() => (props.pane.terminalId ? turnEdits.countOf(props.pane.terminalId) : 0))
  const canTurn = computed(() => !o.isShell.value && !!props.pane.terminalId && !!o.cwd.value && props.pane.state === 'running')
  const panePhone = usePanePhone(() => props.pane.key)
  const headCtx = computed<HeadActionCtx>(() => ({ agent: !o.isShell.value, attach: o.canAttach.value, chat: o.canChat.value, turn: canTurn.value, tools: canTools.value, phone: panePhone.available.value }))
  const pinned = computed(() => new Set(pinnedShown(headCtx.value, o.headWidth.value)))
  const demoted = computed(() => demotedKeys(headCtx.value))
  const turnLabel = computed(() => (turnCount.value ? `${t('v104.turnChanges.menu')} (${turnCount.value})` : t('v104.turnChanges.menu')))

  function openTurn(): void {
    if (props.pane.terminalId) turnChanges.open(props.pane.terminalId, o.cwd.value ?? undefined)
  }

  function openTools(): void {
    const dir = session.value?.cwd || o.cwd.value
    if (dir) ui.sessionTools = { dir, paneKey: props.pane.key }
  }

  const ownProject = computed(() => (props.pane.project && !props.grouped ? folderName(props.pane.project) : null))

  return {
    info,
    isNext,
    procChip,
    session,
    mainAgent,
    context,
    branch,
    ended,
    parked,
    sessionChip,
    waiting,
    askText,
    chipKey,
    workflowStatus,
    peer,
    peerBadge,
    workflowText,
    chipTitle,
    coordinating,
    peerTip,
    peerAria,
    peerSweep,
    hiddenNews,
    hiddenLabel,
    activityText,
    diff,
    compactFlow,
    compactSuggested,
    compactPct,
    isClaude,
    orbitAgents,
    meterOn,
    meterOver,
    gaugeShown,
    canMeterCompact,
    sessionTitle,
    headTip,
    compactStep,
    compactLabel,
    canTools,
    turnCount,
    canTurn,
    panePhone,
    headCtx,
    pinned,
    demoted,
    turnLabel,
    openTurn,
    openTools,
    ownProject,
  }
}

export type TermHead = ReturnType<typeof useTermHead>
