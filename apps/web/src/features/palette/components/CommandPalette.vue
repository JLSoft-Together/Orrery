<script setup lang="ts">
import { modeOf, THEMES } from '../../../core/lib/themes'
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, watch, type Component } from 'vue'
import { useI18n } from 'vue-i18n'
import {
  AArrowDown,
  AArrowUp,
  FileDiff,
  ListChecks,
  ListTodo,
  Type,
  Activity,
  AppWindow,
  Bell,
  ChartColumnBig,
  CornerDownLeft,
  FileDown,
  FolderOpen,
  GraduationCap,
  History,
  Puzzle,
  Keyboard,
  Languages,
  ListFilter,
  Minimize2,
  Moon,
  Search,
  Settings2,
  HardDrive,
  Smartphone,
  Stethoscope,
  FolderSearch,
  Trash2,
  Volume2,
  X,
  Palette,
  Lightbulb,
  GitGraph,
  BookText,
  Inbox,
  Wrench,
  KeyRound,
  Sparkles,
  ShieldCheck,
  Package,
  Layers,
  ClipboardCheck,
  FileText,
  Folder,
  SlidersHorizontal,
  Star,
  Focus,
  FolderPlus,
  Undo2,
  QrCode,
  SmartphoneNfc,
  EyeOff,
  Hourglass,
  Workflow,
  Share,
} from 'lucide-vue-next'
import { DEV_TOOLS } from '@features/resources'
import { useActivityFeedStore } from '@features/activity'
import { retireOverlay, withViewTransition } from '../../../core/lib/motion'
import { desktop, hasExtensions, hasTerminals } from '../../../core/lib/desktop'
import { hasDevices } from '@features/devices'
import { hasDiskMap } from '@features/disk'
import { hasEnvCheck, hasExplorer, hasI18nScan, hasLog } from '../../../core/lib/preview'
import { hasPermAdvisor } from '@features/agent-tools'
import { hasApkSize } from '@features/devices'
import { hasReleaseCheck } from '@features/run'
import { hasCtxSources } from '@features/agent-tools'
import { visibleFonts } from '../../../core/lib/fonts'
import { stepCodeSize } from '../../workspace/composables/useWheelZoom'
import { useFocusMode } from '../../workspace/composables/useFocusMode'
import { shareOn, toggleShareMode } from '../../../core/lib/shareMode'
import { useAccountCommands } from '@features/accounts'
import { useTipsStore } from '@features/update'
import { now, relativeTime, shortPath } from '../../../core/lib/format'
import { highlightRuns } from '../../../core/lib/fuzzy'
import { entries as settingsEntries, nextEntries as settingsNextEntries, searchSettings, type SettingsPage } from '@features/settings'
import { cap, fold, joinPath, listSettings, matchFiles, matchText, parsePrefix, prefixOf, searchable, type PaletteMode, type Searchable } from '../lib/paletteSearch'
import { listFiles, changesStatus, type FileList } from '../../../core/lib/preview'
import { filterProjects, landingTab, projectEntries, type ProjectEntry } from '../../workspace/lib/projectSwitcher'
import { flashSettingRow } from '@features/settings'
import { leaves } from '../../workspace/lib/splitLayout'
import { useProjectMru } from '../../workspace/composables/useProjectMru'
import { useRail } from '../../rail/composables/useRail'
import { useRevealInWorkspace } from '../../workspace/composables/useRevealInWorkspace'
import { useSettingsEnv } from '@features/settings'
import { isMac } from '../../../core/lib/platform'
import { isPaletteKey } from '../lib/paletteKey'
import { keyCombo, shortcutText } from '../../shortcuts/lib/shortcuts'
import { CircleDot, FolderGit2, ListTree, Rows3, TextSearch } from 'lucide-vue-next'
import { hasGhIssues, hasWtSweep, useGitToolsStore } from '@features/git'
import { DENSITIES } from '../../../core/lib/density'
import { openTermSearch } from '../../termSearch/registry'
import { statusMeta } from '../../../core/lib/status'
import { APP_VERSION } from '@features/update'
import { badgeOf } from '../../../core/lib/provider'
import { displayTitle } from '../../../core/lib/title'
import { useAgentsStore } from '../../../core/stores/agents'
import { usePaneInfo } from '../../workspace/composables/usePaneInfo'
import {
  bucketOf,
  compareSessions,
  groupOfSession,
  inNextScope,
  NEXT_GROUP_ORDER,
  NEXT_MODES,
  NEXT_SCOPES,
  nextPrefixOf,
  parseNextPrefix,
  repoName,
  scopeOfMode,
  sessionTerms,
  type NextGroup,
  type NextPrefixMode,
  type SessionBucket,
} from '../../next/lib/palette'
import { canUndoLayout, undoLayout } from '../../next/lib/paletteHooks'
import { useConnectionStore } from '../../../app/stores/connection'
import { useFavoritesStore } from '../../../core/stores/favorites'
import { usePromptsStore } from '@features/agent-tools'
import { usePalettePrompts } from '@features/prompts'
import { usePaletteJinLib } from '../composables/usePaletteJinLib'
import { useInboxStore, useWaitQueueStore } from '@features/click-menu'
import { usePipelineBoardStore } from '@features/pipeline'
import { useTurnEditsStore } from '@features/agent-tools'
import { useTurnChanges } from '@features/git'
import { useClipToPhone, useRemoteStore } from '@features/remote'
import { useSettingsStore } from '../../../core/stores/settings'
import { useUiGenStore } from '../../next/stores/uiGen'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { useUiStore } from '../../../core/stores/ui'
import { presetOf, useWorkspaceStore, workCwd } from '../../workspace/stores/workspace'
import { hasChatView, paneChatTarget, runExport, type ExportHow } from '../../chat'
import { useTelegramStore } from '@features/telegram'
import { useToastsStore } from '../../../core/stores/toasts'
import ArtImage from '../../../core/components/ArtImage.vue'
import TranscriptResults from './TranscriptResults.vue'
import TranscriptChatDialog from './TranscriptChatDialog.vue'
import { useTranscriptSearch } from '../composables/useTranscriptSearch'
import { parseTranscriptQuery, resumeCommand, type TranscriptChatRequest, type TranscriptRow } from '../lib/transcriptSearch'
import { TRANSCRIPT_SEARCH_PREFIX } from '@ccm/shared'
import StatusIcon from '../../../core/components/StatusIcon.vue'

type Group = NextGroup
type Scope = 'all' | 'sessions' | 'projects' | 'commands' | 'files' | 'settings' | 'prompts'

interface Item extends Searchable {
  id: string
  group: Group
  sub?: string
  icon?: Component
  status?: string
  bucket?: SessionBucket
  meta?: SessionMeta
  /** Current state of a preference, shown as an On / Off tag. */
  on?: boolean
  /** Character positions in `label` a fuzzy match hit. */
  marks?: number[]
  run: () => void
  /** Shift+Enter. */
  alt?: () => void
  altHint?: string
}

interface SessionMeta {
  reason: string
  project?: string
  branch?: string
  model?: string | null
  ago?: string | null
}

interface MoreRow {
  more: Group
  hidden: number
}

const { t, locale } = useI18n()
const ui = useUiStore()
const activityFeed = useActivityFeedStore()
const workspace = useWorkspaceStore()
const gitTools = useGitToolsStore()
const turnEdits = useTurnEditsStore()
const turnChanges = useTurnChanges()
const accountCommands = useAccountCommands()
const turnPaneId = computed(() => {
  const id = workspace.active?.terminalId
  return id && turnEdits.countOf(id) ? id : null
})
const tips = useTipsStore()
const terminals = useTerminalsStore()
const telegram = useTelegramStore()
telegram.start()
const toasts = useToastsStore()
const clipToPhone = useClipToPhone()
const favorites = useFavoritesStore()
const settings = useSettingsStore()
const uiGen = useUiGenStore()
const agents = useAgentsStore()
const paneInfo = usePaneInfo()
const minute = computed(() => Math.floor(now.value / 60_000))
const connection = useConnectionStore()
const prompts = usePromptsStore()
const focusMode = useFocusMode()
const inbox = useInboxStore()
const waitQueue = useWaitQueueStore()
const pipelineBoard = usePipelineBoardStore()
const remote = useRemoteStore()
const rail = useRail()
const projectMru = useProjectMru()
const reveal = useRevealInWorkspace()
const settingsEnv = useSettingsEnv()

const query = ref('')
const scope = ref<Scope>('all')
const active = ref(0)
const input = ref<HTMLInputElement | null>(null)
const list = ref<HTMLElement | null>(null)
let restoreFocus: HTMLElement | null = null

const STATUS_RANK: Record<string, number> = { waiting: 0, working: 1, error: 2, idle: 3, unknown: 4, stale: 5 }
const CLASSIC_GROUP_ORDER: Group[] = ['sessions', 'projects', 'favorites', 'files', 'nav', 'actions', 'prefs', 'help', 'settings']
const CLASSIC_SCOPES: Scope[] = ['all', 'sessions', 'projects', 'commands', 'files', 'settings']
const MODE_SCOPE: Record<PaletteMode, Scope> = { actions: 'commands', sessions: 'sessions', files: 'files', settings: 'settings' }
const CLASSIC_MODES: PaletteMode[] = ['actions', 'sessions', 'files', 'settings']
const classicInScope = (g: Group, s: Scope) =>
  s === 'all' || s === g || (s === 'projects' && g === 'favorites') || (s === 'commands' && g !== 'sessions' && g !== 'projects' && g !== 'favorites' && g !== 'files' && g !== 'settings')

const isNext = computed(() => uiGen.isNext)
const GROUP_ORDER = computed<Group[]>(() => (isNext.value ? [...NEXT_GROUP_ORDER] : CLASSIC_GROUP_ORDER))
const SCOPES = computed<Scope[]>(() => (isNext.value ? [...NEXT_SCOPES] : CLASSIC_SCOPES))
const MODES = computed<(PaletteMode | NextPrefixMode)[]>(() => (isNext.value ? [...NEXT_MODES] : CLASSIC_MODES))
const inScope = (g: Group, s: Scope) => (isNext.value ? inNextScope(g, s as (typeof NEXT_SCOPES)[number]) : classicInScope(g, s))
const prefixFor = (m: PaletteMode | NextPrefixMode): string => (isNext.value ? nextPrefixOf(m as NextPrefixMode) : prefixOf(m as PaletteMode))

const transcriptQuery = computed(() => (ui.paletteOpen ? parseTranscriptQuery(query.value) : null))
const inTranscript = computed(() => transcriptQuery.value !== null)
const transcript = useTranscriptSearch(transcriptQuery)
const transcriptChat = ref<TranscriptChatRequest | null>(null)

const parsed = computed<{ mode: PaletteMode | NextPrefixMode | null; text: string }>(() => (isNext.value ? parseNextPrefix(query.value) : parsePrefix(query.value)))
const text = computed(() => parsed.value.text)
const promptItems = usePalettePrompts(() => (parsed.value.mode === 'prompts' ? text.value : null), (q) => (query.value = q))
const libItems = usePaletteJinLib(() => query.value)
const scopeNow = computed<Scope>(() =>
  parsed.value.mode ? (isNext.value ? scopeOfMode(parsed.value.mode as NextPrefixMode) : MODE_SCOPE[parsed.value.mode as PaletteMode]) : scope.value,
)

const tabFocusedAt = (tabKey: string): number => {
  const tab = workspace.tabs.find((x) => x.key === tabKey)
  if (!tab) return 0
  return Math.max(0, ...leaves(tab.root).map((k) => workspace.panes.find((p) => p.key === k)?.focusedAt ?? 0))
}

function openProject(entry: ProjectEntry, newTab: boolean): void {
  ui.setView('workspace')
  const tabKey = newTab ? undefined : landingTab(entry.tabKeys, tabFocusedAt)
  if (tabKey) workspace.activateTab(tabKey)
  else workspace.launch(workspace.preset, entry.dir, undefined, { tab: newTab })
}

const projectItem = (e: ProjectEntry, marks?: number[]): Item => ({
  id: `p:${e.key}`,
  group: 'projects',
  ...searchable(e.name, e.dir, e.branch),
  sub: [e.branch, shortPath(e.dir), e.tabs ? t('paletteV80.project.tabs', { n: e.tabs }, e.tabs) : null].filter(Boolean).join(', '),
  icon: e.favorite ? Star : Folder,
  status: e.needs ? 'waiting' : e.failed ? 'error' : undefined,
  marks,
  run: () => openProject(e, false),
  alt: () => openProject(e, true),
  altHint: t('paletteV80.newTab'),
})

const projects = computed(() => projectEntries({ clusters: rail.clusters.value, mru: projectMru.mru.value, favorites: favorites.list }))
const projectItems = computed<Item[]>(() => (hasTerminals ? projects.value.map((e) => projectItem(e)) : []))

const activeCwd = (): string | undefined => {
  const pane = workspace.active
  if (!pane) return undefined
  return pane.kind === 'changes' || pane.kind === 'log' ? (pane.root ?? pane.cwd) : workCwd(pane)
}

const files = shallowRef<FileList | null>(null)
const fileState = ref<'idle' | 'loading' | 'failed' | 'none'>('idle')
let fileLoad = 0

async function loadFiles(): Promise<void> {
  const run = ++fileLoad
  files.value = null
  const cwd = activeCwd()
  if (!cwd) {
    fileState.value = 'none'
    return
  }
  fileState.value = 'loading'
  const status = await changesStatus(cwd)
  if (run !== fileLoad) return
  const res = await listFiles(status.ok ? status.root : cwd)
  if (run !== fileLoad) return
  files.value = res
  fileState.value = res ? 'idle' : 'failed'
}

const inboxNeeds = computed(() => new Map(inbox.items.filter((i) => i.terminalId && i.reason !== 'note' && i.reason !== 'done').map((i) => [i.terminalId!, i.since] as const)))

const items = computed<Item[]>(() => {
  const next = isNext.value
  const ranked = next
    ? terminals.list
        .map((x) => ({ x, bucket: bucketOf({ status: x.status, attention: workspace.paneByTerminal.get(x.id)?.attention, needs: inboxNeeds.value.has(x.id) }), since: inboxNeeds.value.get(x.id) ?? x.statusSince }))
        .sort(compareSessions)
    : [...terminals.list].sort((a, b) => (STATUS_RANK[a.status] ?? 9) - (STATUS_RANK[b.status] ?? 9)).map((x) => ({ x, bucket: undefined, since: undefined }))
  const sessions: Item[] = ranked
    .map(({ x, bucket }) => {
      const title = displayTitle(x)
      const live = x.status !== 'stale'
      const badge = badgeOf(x)
      const provider = badge ? t(`provider.${badge}`) : null
      const reopen = !live && reveal.canReopen(x)
      const model = next ? paneInfo.modelOf(x.id) : null
      const pane = next ? workspace.paneByTerminal.get(x.id) : undefined
      const tool = next && x.status === 'working' ? (agents.mainOf(x.id)?.currentTool ?? null) : null
      const state = next ? paneInfo.stateText(pane) : null
      const reason = [state ?? t(statusMeta(x.status).labelKey), tool].filter(Boolean).join(': ')
      return {
        id: `s:${x.id}`,
        group: 'sessions' as const,
        bucket,
        ...searchable(title, x.title, x.cwd, x.gitBranch, x.status, provider, ...(next ? sessionTerms({ model, branch: x.gitBranch, cwd: x.cwd }) : [])),
        sub: [provider, t(statusMeta(x.status).labelKey), x.gitBranch, shortPath(x.cwd)].filter(Boolean).join(', '),
        meta: next ? { reason, project: repoName(x.cwd), branch: x.gitBranch, model, ago: relativeTime(x.statusSince, locale.value, (minute.value + 1) * 60_000) } : undefined,
        status: x.status,
        run: () => {
          if (next) {
            paneInfo.goToPeer(x.id)
            return
          }
          ui.setView('monitor')
          ui.focusTerminal(x.id)
        },
        alt: reopen ? () => void reveal.reopen(x) : live && x.processId ? () => connection.focusWindow(x.id) : undefined,
        altHint: reopen ? t('paletteV80.resume') : t('palette.jump'),
      }
    })
  const favs: Item[] = hasTerminals
    ? []
    : favorites.list.map((f) => ({
        id: `f:${f.dir}`,
        group: 'favorites' as const,
        ...searchable(f.label, f.dir),
        sub: shortPath(f.dir),
        icon: FolderOpen,
        run: () => connection.openFavorite(f.dir, 'new'),
        alt: () => connection.openFavorite(f.dir, 'continue'),
        altHint: t('palette.continue'),
      }))
  const ended = terminals.list.filter((x) => x.status === 'stale').length
  const exportTarget = hasChatView && workspace.active ? paneChatTarget({ key: workspace.active.key, preset: presetOf(workspace.active), terminalId: workspace.active.terminalId, agentSessionId: workspace.active.agentSessionId, cwd: workCwd(workspace.active) }, workspace.active.terminalId ? terminals.byId[workspace.active.terminalId] : undefined) : null
  const exportRun = async (how: ExportHow): Promise<void> => {
    if (!exportTarget) return
    const outcome = await runExport(exportTarget, how)
    if (outcome === 'cancelled') return
    toasts.push({ id: 'chat-export', kind: 'info', text: t(`chatExport.result.${outcome}`), timeoutMs: 4000 })
  }
  const commands: Omit<Item, 'exact' | 'hay'>[] = [
    ...(exportTarget
      ? (['copy', 'save', ...(telegram.ready && telegram.enabled ? ['telegram'] : [])] as ExportHow[]).map((how) => ({ id: `c:chat-export-${how}`, group: 'actions' as const, label: t(`chatExport.palette.${how}`), sub: t('chatExport.palette.sub'), icon: Share, run: () => void exportRun(how) }))
      : []),
    { id: 'c:monitor', group: 'nav', label: t('palette.goMonitor'), icon: Activity, run: () => ui.setView('monitor') },
    { id: 'c:usage', group: 'nav', label: t('palette.goUsage'), icon: ChartColumnBig, run: () => ui.setView('usage') },
    { id: 'c:history', group: 'nav', label: t('palette.goHistory'), icon: History, run: () => ui.setView('history') },
    {
      id: 'c:prompt-search',
      group: 'nav',
      label: t('promptSearch.palette'),
      icon: History,
      run: () => {
        ui.setView('history')
        ui.promptSearchFocus = true
      },
    },
    ...(hasExtensions ? [{ id: 'c:extensions', group: 'nav' as const, label: t('palette.goExtensions'), icon: Puzzle, run: () => ui.setView('extensions') }] : []),
    ...(hasDevices ? [{ id: 'c:devices', group: 'nav' as const, label: t('palette.goDevices'), icon: Smartphone, run: () => ui.setView('devices') }] : []),
    ...(hasDiskMap ? [{ id: 'c:disk', group: 'nav' as const, label: t('diskMap.goDisk'), icon: HardDrive, run: () => ui.setView('disk') }] : []),
    ...(remote.supported
      ? [
          { id: 'c:phone-pair', group: 'actions' as const, label: t('mistRemote.palette.pair'), sub: remote.enabled ? t('mistRemote.palette.pairSub') : t('mistRemote.palette.pairOff'), icon: QrCode, run: () => openPhone(true) },
          {
            id: 'c:phone-devices',
            group: 'nav' as const,
            label: t('mistRemote.palette.devices'),
            sub: t('mistRemote.palette.devicesSub', { n: remote.connected, total: remote.devices.filter((d) => d.state !== 'revoked').length }),
            icon: SmartphoneNfc,
            run: () => openPhone(false),
          },
          { id: 'c:phone-clip', group: 'actions' as const, label: t('remoteClip.palette'), sub: t('remoteClip.paletteSub'), icon: Share, run: () => void clipToPhone.send() },
        ]
      : []),
    ...(hasTerminals && hasLog
      ? [
          {
            id: 'c:gitlog',
            group: 'nav' as const,
            label: t('workspace.log.palette'),
            icon: GitGraph,
            run: () => {
              const pane = workspace.active
              const cwd = pane ? (pane.kind === 'changes' || pane.kind === 'log' ? (pane.root ?? pane.cwd) : workCwd(pane)) : workspace.recentDirs[0]
              if (!cwd) return
              ui.setView('workspace')
              workspace.openLog(cwd)
            },
          },
        ]
      : []),
    ...(hasTerminals && hasGhIssues
      ? [
          {
            id: 'c:gh-issue',
            group: 'actions' as const,
            label: t('v117git.issue.palette'),
            sub: t('v117git.issue.paletteSub'),
            icon: CircleDot,
            run: () => {
              const pane = workspace.active
              const cwd = pane ? (pane.kind === 'changes' || pane.kind === 'log' ? (pane.root ?? pane.cwd) : workCwd(pane)) : workspace.recentDirs[0]
              if (cwd) gitTools.openIssue(cwd)
            },
          },
        ]
      : []),
    ...(hasTerminals && hasWtSweep
      ? [{ id: 'c:wt-sweep', group: 'actions' as const, label: t('v117git.sweep.palette'), sub: t('v117git.sweep.paletteSub'), icon: FolderGit2, run: () => gitTools.openSweep() }]
      : []),
    ...(hasTerminals
      ? [
          {
            id: 'c:projects',
            group: 'nav' as const,
            label: t('projectSwitcher.palette'),
            sub: isMac ? '⌃⌥P' : 'Ctrl+Alt+P',
            icon: FolderSearch,
            run: () => {
              ui.setView('workspace')
              ui.projectSwitcher = true
            },
          },
          {
            id: 'c:addGroup',
            group: 'actions' as const,
            label: t('groupsV99.palette'),
            sub: isMac ? '⌃⌥G' : 'Ctrl+Alt+G',
            icon: FolderPlus,
            run: () => {
              ui.setView('workspace')
              ui.addGroupAsk++
            },
          },
          {
            id: 'c:focusMode',
            group: 'actions' as const,
            label: t('tabsV93.palette'),
            sub: isMac ? '⌘.' : 'Ctrl+.',
            icon: Focus,
            run: () => {
              ui.setView('workspace')
              focusMode.toggle()
            },
          },
          {
            id: 'c:prompts',
            group: 'actions' as const,
            label: t('workspace.prompts.palette'),
            sub: isMac ? '⇧⌘P' : 'Alt+Shift+P',
            icon: BookText,
            run: () => {
              ui.setView('workspace')
              prompts.open = true
            },
          },
          {
            id: 'c:termSearch',
            group: 'actions' as const,
            label: t('termSearchV109.palette'),
            sub: shortcutText('wsTermSearch', isMac),
            icon: TextSearch,
            run: () => {
              ui.setView('workspace')
              openTermSearch()
            },
          },
        ]
      : []),
    ...(hasTerminals && hasExplorer
      ? [
          {
            id: 'c:plan',
            group: 'actions' as const,
            label: t('workspace.plan.palette'),
            sub: t('workspace.plan.paletteSub'),
            icon: ListTodo,
            run: () => {
              ui.setView('workspace')
              ui.planBoard = { dir: null }
            },
          },
        ]
      : []),
    ...(hasTerminals && hasEnvCheck
      ? [
          {
            id: 'c:env',
            group: 'actions' as const,
            label: t('workspace.envCheck.palette'),
            sub: t('workspace.envCheck.paletteSub'),
            icon: KeyRound,
            run: () => {
              ui.setView('workspace')
              ui.envCheck = { dir: null }
            },
          },
        ]
      : []),
    ...(hasTerminals && hasI18nScan
      ? [
          {
            id: 'c:i18n',
            group: 'actions' as const,
            label: t('workspace.i18nScan.palette'),
            sub: t('workspace.i18nScan.paletteSub'),
            icon: Languages,
            run: () => {
              ui.setView('workspace')
              ui.i18nScan = { dir: null }
            },
          },
          {
            id: 'c:strings',
            group: 'actions' as const,
            label: t('stringsTable.palette'),
            sub: t('stringsTable.paletteSub'),
            icon: Languages,
            run: () => {
              ui.setView('workspace')
              ui.stringsTable = { dir: null, focus: null }
            },
          },
        ]
      : []),
    ...(hasTerminals && hasApkSize
      ? [
          {
            id: 'c:apk-size',
            group: 'actions' as const,
            label: t('apkSize.palette'),
            sub: t('apkSize.paletteSub'),
            icon: Package,
            run: () => {
              ui.setView('workspace')
              ui.apkSize = { path: null, root: null }
            },
          },
        ]
      : []),
    ...(hasTerminals && hasReleaseCheck
      ? [
          {
            id: 'c:release-check',
            group: 'actions' as const,
            label: t('releaseCheck.palette'),
            sub: t('releaseCheck.paletteSub'),
            icon: ClipboardCheck,
            run: () => {
              ui.setView('workspace')
              ui.releaseCheck = { dir: null }
            },
          },
        ]
      : []),
    ...(hasTerminals && hasPermAdvisor
      ? [
          {
            id: 'c:perms',
            group: 'actions' as const,
            label: t('permAdvisor.palette'),
            sub: t('permAdvisor.paletteSub'),
            icon: ShieldCheck,
            run: () => {
              ui.setView('workspace')
              ui.permAdvisor = { dir: null }
            },
          },
        ]
      : []),
    ...(hasTerminals && hasCtxSources
      ? [
          {
            id: 'c:context',
            group: 'actions' as const,
            label: t('ctxSources.palette'),
            sub: t('ctxSources.paletteSub'),
            icon: Layers,
            run: () => {
              ui.setView('workspace')
              ui.contextSources = { cwd: null, terminalId: null }
            },
          },
        ]
      : []),
    { id: 'c:compact', group: 'nav', label: ui.compact ? t('compact.exit') : t('compact.enter'), icon: Minimize2, run: () => (ui.compact ? ui.leaveCompact() : ui.toggleCompact()) },
    { id: 'c:inbox', group: 'actions', label: t('inbox.palette'), sub: t('inbox.button', { n: inbox.items.length }, inbox.items.length), icon: Inbox, run: () => !inbox.open && inbox.toggle() },
    ...(turnPaneId.value
      ? [{ id: 'c:turnChanges', group: 'actions' as const, label: t('v104.turnChanges.command'), sub: String(turnEdits.countOf(turnPaneId.value)), icon: FileDiff, run: () => turnPaneId.value && turnChanges.open(turnPaneId.value) }]
      : []),
    { id: 'c:recap', group: 'actions', label: t('palette.recap'), icon: FileDown, run: () => ui.openRecap() },
    ...DEV_TOOLS.map((id) => ({
      id: `c:tool:${id}`,
      group: 'actions' as const,
      label: t('workspace.devTools.palette', { name: t(`workspace.devTools.tab.${id}`) }),
      sub: t(`workspace.devTools.sub.${id}`),
      icon: Wrench,
      run: () => (ui.devTools = id),
    })),
    ...(ended ? [{ id: 'c:clear', group: 'actions' as const, label: t('sessions.clearEnded', { n: ended }), icon: Trash2, run: () => void connection.dismissEnded() }] : []),
    {
      id: 'c:ui-generation',
      group: 'prefs',
      label: uiGen.isNext ? t('mist.switch.backClassic') : t('mist.switch.tryNext'),
      icon: Palette,
      run: () => withViewTransition(() => uiGen.toggleGeneration()),
    },
    ...(uiGen.isNext && canUndoLayout() ? [{ id: 'c:undo-layout', group: 'actions' as const, label: t('mist.cmdk.undoLayout'), icon: Undo2, run: () => void undoLayout() }] : []),
    { id: 'c:notify', group: 'prefs', label: t('settings.notifyEnable'), icon: Bell, on: settings.notifyEnabled, run: () => void settings.toggleNotifications() },
    { id: 'c:sound', group: 'prefs', label: t('settings.sound'), icon: Volume2, on: settings.sound, run: () => (settings.sound = !settings.sound) },
    { id: 'c:theme', group: 'prefs', label: t('palette.darkTheme'), icon: Moon, on: modeOf(settings.theme) === 'dark', run: () => settings.toggleTheme() },
    ...THEMES.map((th) => ({
      id: `c:theme:${th.id}`,
      group: 'prefs' as const,
      label: t('palette.themeNamed', { name: `${th.name} ${t(th.mode === 'dark' ? 'settings.themeDark' : 'settings.themeLight')}` }),
      icon: Palette,
      on: settings.theme === th.id,
      run: () => withViewTransition(() => settings.setTheme(th.id)),
    })),
    ...(['code', 'ui'] as const).flatMap((kind) =>
      visibleFonts(kind, desktop?.platform).map((f) => ({
        id: `c:font:${kind}:${f.id}`,
        group: 'prefs' as const,
        label: t(kind === 'code' ? 'fonts.paletteCode' : 'fonts.paletteUi', { name: f.id === 'system' ? t('fonts.system') : f.name }),
        icon: Type,
        on: (kind === 'code' ? settings.codeFont : settings.uiFont) === f.id,
        run: () => (kind === 'code' ? settings.setCodeFont(f.id) : settings.setUiFont(f.id)),
      })),
    ),
    { id: 'c:codeLarger', group: 'prefs', label: t('fonts.paletteLarger'), sub: t('fonts.px', { n: settings.codeFontSize }), icon: AArrowUp, run: () => stepCodeSize(settings, 1) },
    { id: 'c:codeSmaller', group: 'prefs', label: t('fonts.paletteSmaller'), sub: t('fonts.px', { n: settings.codeFontSize }), icon: AArrowDown, run: () => stepCodeSize(settings, -1) },
    ...(uiGen.isNext
      ? DENSITIES.map((d) => ({
          id: `c:density:${d}`,
          group: 'prefs' as const,
          label: t('themeV96.density.cmd', { name: t(`themeV96.density.${d}`) }),
          icon: Rows3,
          on: settings.density === d,
          run: () => (settings.density = d),
        }))
      : []),
    { id: 'c:keyHints', group: 'prefs', label: t('keys.hints'), icon: Keyboard, on: settings.keyHints, run: () => (settings.keyHints = !settings.keyHints) },
    { id: 'c:tools', group: 'prefs', label: t('palette.toolsPref'), icon: ListFilter, on: !settings.hideTools, run: () => (settings.hideTools = !settings.hideTools) },
    { id: 'c:lang', group: 'prefs', label: t('palette.language'), sub: settings.locale === 'vi' ? 'Tiếng Việt → English' : 'English → Tiếng Việt', icon: Languages, run: () => settings.toggleLocale() },
    { id: 'c:settings', group: 'help', label: t('palette.openSettings'), icon: Settings2, run: () => (ui.settingsOpen = true) },
    { id: 'c:shareMode', group: 'actions' as const, label: t(shareOn.value ? 'shareMode.paletteOn' : 'shareMode.palette'), sub: isMac ? '⌃⌥H' : 'Ctrl+Alt+H', icon: EyeOff, run: toggleShareMode },
    { id: 'c:pipelineBoard', group: 'actions' as const, label: t('pipelineG8.palette'), sub: t('pipelineG8.paletteSub'), icon: Workflow, on: pipelineBoard.open, run: () => pipelineBoard.toggle() },
    { id: 'c:waitQueue', group: 'actions' as const, label: t('waitQueue.palette'), icon: Hourglass, on: waitQueue.open, run: () => waitQueue.toggle() },
    ...accountCommands.value,
    { id: 'c:whatsNew', group: 'help', label: t('whatsNew.open'), sub: APP_VERSION, icon: Sparkles, run: () => (ui.whatsNewOpen = true) },
    { id: 'c:keys', group: 'help', label: t('keys.title'), sub: '?', icon: Keyboard, run: () => (ui.shortcutsOpen = true) },
    { id: 'c:tour', group: 'help', label: t('tour.open'), icon: GraduationCap, run: () => (ui.tourOpen = 'monitor') },
    ...(hasTerminals
      ? [
          { id: 'c:tourWorkspace', group: 'help' as const, label: t('wsHelp.tour'), icon: GraduationCap, run: () => (ui.tourOpen = 'workspace' as const) },
          { id: 'c:tips', group: 'prefs' as const, label: t('tips.setting'), icon: Lightbulb, on: !tips.state.off, run: () => tips.setOff(!tips.state.off) },
        ]
      : []),
    { id: 'c:activity', group: 'nav', label: t('actFeed.palette'), sub: t('actFeed.paletteHint'), icon: ListTree, run: () => activityFeed.show('all') },
    { id: 'c:diag', group: 'help', label: t('diag.title'), icon: Stethoscope, run: () => (ui.diagnosticsOpen = true) },
    ...(desktop ? [{ id: 'c:setup', group: 'help' as const, label: t('setup.open'), sub: t('setup.openHint'), icon: ListChecks, run: () => openSetting('general', 'setup') }] : []),
  ]
  return [...sessions, ...favs, ...commands.map((c) => ({ ...c, ...searchable(c.label, c.sub) }))]
})

// One letter is too vague for files, and settings only join the mixed view once something is typed.
const wantFiles = computed(() => scopeNow.value === 'files' || text.value.length >= 2)
const wantSettings = computed(() => scopeNow.value === 'settings' || text.value !== '')

const localMatches = computed<Item[]>(() => {
  const found = matchText(items.value, text.value)
  const known = text.value ? filterProjects(projects.value, text.value).map((h) => projectItem(h.entry, h.name)) : projectItems.value
  return [...found, ...(hasTerminals ? known : [])]
})

function openPhone(pair: boolean): void {
  if (pair) remote.askPair()
  openSetting('remote', pair ? 'remoteAdd' : 'remoteDevices')
}

function openSetting(page: SettingsPage, id: string): void {
  ui.settingsPage = page
  ui.settingsOpen = true
  flashSettingRow(id)
}

const settingItems = computed<Item[]>(() => {
  if (!wantSettings.value) return []
  const all = uiGen.isNext ? settingsNextEntries(isMac) : settingsEntries(isMac)
  const tr = (k: string): string => t(k)
  const hits = text.value ? searchSettings(text.value, all, settingsEnv.value, tr) : listSettings(all, settingsEnv.value, tr)
  return hits.map((h) => ({
    id: `set:${h.page}:${h.id}`,
    group: 'settings' as const,
    ...searchable(h.label),
    sub: t(`settingsV79.pages.${h.page}`),
    icon: SlidersHorizontal,
    run: () => openSetting(h.page, h.id),
  }))
})

function openFile(root: string, rel: string, line: number | undefined, split: boolean): void {
  ui.setView('workspace')
  const key = workspace.activeKey
  withViewTransition(() => workspace.openFile(joinPath(root, rel), line, split && key ? { cwd: root, split: { key, dir: 'row' } } : { cwd: root }))
}

const fileItems = computed<Item[]>(() => {
  const list = files.value
  if (!list || !wantFiles.value) return []
  const found = matchFiles(list.files, text.value, { min: scopeNow.value === 'files' ? 0 : 2 })
  return found.hits.map((hit) => {
    const cut = hit.item.lastIndexOf('/') + 1
    const dir = cut ? hit.item.slice(0, cut - 1) : ''
    return {
      id: `file:${hit.item}`,
      group: 'files' as const,
      ...searchable(hit.item.slice(cut)),
      sub: [dir, found.line ? t('paletteV80.files.line', { n: found.line }) : null].filter(Boolean).join(', ') || undefined,
      marks: hit.positions.filter((p) => p >= cut).map((p) => p - cut),
      icon: FileText,
      run: () => openFile(list.root, hit.item, found.line, false),
      alt: () => openFile(list.root, hit.item, found.line, true),
      altHint: t('workspace.quickOpen.hints.split'),
    }
  })
})

const matched = computed<Item[]>(() => {
  const all = [...localMatches.value, ...fileItems.value, ...settingItems.value, ...promptItems.value, ...libItems.value]
  if (!isNext.value) return all
  const hasText = !!text.value
  return all.map((x) => (x.bucket ? { ...x, group: groupOfSession(x.bucket, hasText) } : x))
})
const filtered = computed(() => matched.value.filter((x) => inScope(x.group, scopeNow.value)))
const scopeCounts = computed(() => Object.fromEntries(SCOPES.value.map((s) => [s, matched.value.filter((x) => inScope(x.group, s)).length])) as Record<Scope, number>)

const expanded = ref(new Set<Group>())
type Row = (Item | MoreRow) & { index: number }
const isMore = (r: Row): r is MoreRow & { index: number } => 'more' in r

const groupLabel = (g: Group): string =>
  g === 'needs' || g === 'running' || g === 'doneUnseen' || g === 'recent'
    ? t(`mist.cmdk.group.${g}`)
    : g === 'projects' || g === 'files' || g === 'settings' ? t(`paletteV80.group.${g}`) : t(`palette.group.${g}`)

const groups = computed(() => {
  let index = 0
  const single = scopeNow.value !== 'all'
  return GROUP_ORDER.value.flatMap((g) => {
    const inGroup = filtered.value.filter((x) => x.group === g)
    if (!inGroup.length) return []
    const { shown, hidden } = single ? { shown: inGroup, hidden: 0 } : cap(inGroup, expanded.value.has(g))
    const rows: Row[] = shown.map((x) => ({ ...x, index: index++ }))
    if (hidden) rows.push({ more: g, hidden, index: index++ })
    return [{ key: g, label: groupLabel(g), total: inGroup.length, items: rows }]
  })
})
const flat = computed(() => groups.value.flatMap((g) => g.items))
const navCount = computed(() => (inTranscript.value ? transcript.rows.value.length : flat.value.length))

const fileNote = computed(() => {
  if (scopeNow.value !== 'files') return null
  if (fileState.value === 'none') return t('paletteV80.files.noProject')
  if (fileState.value === 'loading') return t('paletteV80.files.loading')
  if (fileState.value === 'failed') return t('paletteV80.files.failed')
  return null
})

const tokens = computed(() => fold(text.value).split(/\s+/).filter(Boolean))

/** Splits a label into matched / unmatched runs; folding keeps precomposed text the same length. */
function parts(item: Item): { text: string; hit: boolean }[] {
  const label = item.label
  if (item.marks) return highlightRuns(label, item.marks)
  const folded = fold(label)
  if (!tokens.value.length || folded.length !== label.length) return [{ text: label, hit: false }]
  const mark = new Array<boolean>(label.length).fill(false)
  for (const tk of tokens.value) {
    let from = folded.indexOf(tk)
    while (from >= 0) {
      for (let i = from; i < from + tk.length; i++) mark[i] = true
      from = folded.indexOf(tk, from + tk.length)
    }
  }
  const out: { text: string; hit: boolean }[] = []
  for (let i = 0; i < label.length; i++) {
    const last = out[out.length - 1]
    if (last && last.hit === mark[i]) last.text += label[i]
    else out.push({ text: label[i]!, hit: mark[i]! })
  }
  return out
}

watch([query, scope], () => {
  active.value = 0
  expanded.value = new Set()
})
watch(
  () => navCount.value,
  (n) => {
    if (active.value > n - 1) active.value = Math.max(0, n - 1)
  },
)

function close(): void {
  ui.paletteOpen = false
}

function choose(item: Row | undefined, alt: boolean): void {
  if (!item) return
  if (isMore(item)) {
    expanded.value = new Set(expanded.value).add(item.more)
    return
  }
  close()
  // After the close watcher has put focus back, so a navigating action keeps the focus it sets.
  void nextTick(() => (alt && item.alt ? item.alt() : item.run()))
}

function resumeTranscript(row: TranscriptRow): void {
  const s = row.session
  const open_ = workspace.panes.find((p) => p.agentSessionId === s.sessionId && (p.state === 'running' || p.state === 'starting'))
  const cmd = resumeCommand(s)
  if (!open_ && (!hasTerminals || !cmd)) {
    toasts.push({ id: 'transcript-resume', kind: 'info', text: t('paletteF3.noResume'), timeoutMs: 4000 })
    return
  }
  ui.setView('workspace')
  if (open_) workspace.activate(open_.key)
  else if (cmd) workspace.runScript(s.cwd, cmd, { typeOnly: true })
}

function chooseTranscript(index: number, alt: boolean): void {
  const row = transcript.rows.value[index]
  if (!row) return
  close()
  void nextTick(() => {
    if (alt || !hasChatView) resumeTranscript(row)
    else transcriptChat.value = { session: row.session, turn: row.hit.turn }
  })
}

function openChatFile(path: string): void {
  transcriptChat.value = null
  ui.setView('workspace')
  workspace.openFile(path)
}

function move(delta: number): void {
  const n = navCount.value
  if (!n) return
  active.value = (active.value + delta + n) % n
  void nextTick(() => list.value?.querySelector(`[data-index="${active.value}"]`)?.scrollIntoView({ block: 'nearest' }))
}

function setScope(next: Scope): void {
  if (parsed.value.mode) query.value = parsed.value.text
  scope.value = next
}

function cycleScope(delta: number): void {
  const all = SCOPES.value
  setScope(all[(all.indexOf(scopeNow.value) + delta + all.length) % all.length]!)
}

function onScopeKey(e: KeyboardEvent): void {
  if (!isNext.value) return
  const step = e.key === 'ArrowRight' || e.key === 'ArrowDown' ? 1 : e.key === 'ArrowLeft' || e.key === 'ArrowUp' ? -1 : 0
  if (!step) return
  e.preventDefault()
  cycleScope(step)
  void nextTick(() => document.querySelector<HTMLElement>(`[data-palette-scope="${scopeNow.value}"]`)?.focus())
}

function clearQuery(): void {
  query.value = ''
  input.value?.focus()
}

function startTranscript(): void {
  query.value = TRANSCRIPT_SEARCH_PREFIX
  input.value?.focus()
}

function startMode(mode: PaletteMode | NextPrefixMode): void {
  query.value = prefixFor(mode)
  input.value?.focus()
}

function onKey(e: KeyboardEvent): void {
  if (e.key === 'ArrowDown') {
    e.preventDefault()
    move(1)
  } else if (e.key === 'ArrowUp') {
    e.preventDefault()
    move(-1)
  } else if (e.key === 'Enter') {
    e.preventDefault()
    if (inTranscript.value) chooseTranscript(active.value, e.shiftKey)
    else choose(flat.value[active.value], e.shiftKey)
  } else if (e.key === 'Escape') {
    e.preventDefault()
    if (query.value) query.value = ''
    else close()
  } else if (e.key === 'Tab' && !isNext.value) {
    e.preventDefault()
    cycleScope(e.shiftKey ? -1 : 1)
  }
}

function onGlobalKey(e: KeyboardEvent): void {
  // Inside a terminal Ctrl+K belongs to the shell / agent (kill line).
  if (isPaletteKey(e, !!(e.target as Element | null)?.closest?.('.xterm'), isMac)) {
    e.preventDefault()
    ui.paletteOpen = !ui.paletteOpen
  }
}

watch(
  () => ui.paletteOpen,
  async (open) => {
    if (open) {
      restoreFocus = document.activeElement as HTMLElement | null
      query.value = ''
      scope.value = 'all'
      active.value = 0
      expanded.value = new Set()
      filesAsked = false
      await nextTick()
      input.value?.focus()
    } else {
      fileLoad++
      files.value = null
      fileState.value = 'idle'
      if (restoreFocus?.isConnected) restoreFocus.focus()
      restoreFocus = null
    }
  },
)

// The project's file list is only fetched once a search could use it.
let filesAsked = false
watch(
  () => ui.paletteOpen && (scopeNow.value === 'files' || (scopeNow.value === 'all' && text.value.length >= 2)),
  (want) => {
    if (!want || filesAsked) return
    filesAsked = true
    void loadFiles()
  },
)

onMounted(() => document.addEventListener('keydown', onGlobalKey))
onBeforeUnmount(() => document.removeEventListener('keydown', onGlobalKey))

const activeId = computed(() => (active.value < navCount.value ? `palette-opt-${active.value}` : undefined))
const emptyText = computed(() => fileNote.value ?? (query.value ? t('palette.emptyFor', { q: query.value }) : t('palette.empty')))
const HINTS = [
  { key: 'move', keys: '↑ ↓' },
  { key: 'open', keys: 'Enter' },
  { key: 'scope', keys: 'Tab' },
  { key: 'close', keys: 'Esc' },
] as const
</script>

<template>
  <Teleport to="body">
    <Transition name="ccm-dialog" @before-leave="(el) => retireOverlay(el.firstElementChild!)">
      <div v-if="ui.paletteOpen" class="fixed inset-0 z-50 flex items-start justify-center ccm-scrim px-3 pt-[8vh] sm:px-4 sm:pt-[12vh]" @mousedown.self="close">
        <div
          role="dialog"
          aria-modal="true"
          :aria-label="t('palette.title')"
          class="flex max-h-[min(78vh,620px)] w-full max-w-[640px] flex-col overflow-hidden ccm-sheet"
          :data-palette-ui="isNext ? 'next' : undefined"
        >
          <div class="flex items-center gap-3 px-5 pt-2">
            <Search :size="19" class="shrink-0 text-ink-muted" aria-hidden="true" />
            <input
              ref="input"
              v-model="query"
              type="text"
              role="combobox"
              aria-expanded="true"
              aria-controls="palette-list"
              aria-autocomplete="list"
              :aria-activedescendant="activeId"
              :aria-label="t('palette.title')"
              :placeholder="isNext ? t('mist.cmdk.placeholder') : t('paletteV80.placeholder')"
              class="ccm-bare-input h-14 min-w-0 flex-1 bg-transparent text-base text-ink outline-none placeholder:text-ink-faint"
              autocomplete="off"
              spellcheck="false"
              @keydown="onKey"
            />
            <button
              v-if="query"
              type="button"
              class="ccm-btn-plain shrink-0"
              :aria-label="t('palette.clear')"
              :title="t('palette.clear')"
              @mousedown.prevent
              @click="clearQuery"
            >
              <X :size="16" aria-hidden="true" />
            </button>
            <kbd v-else-if="!isNext" class="hidden shrink-0 rounded-inner bg-fill px-1.5 py-0.5 font-sans text-2xs text-ink-faint sm:inline">Esc</kbd>
          </div>

          <div v-if="inTranscript" class="flex h-9 items-center border-b border-line px-5 text-xs font-medium text-ink" data-palette-transcript-mode>{{ t('paletteF3.mode') }}</div>
          <div v-else class="flex gap-4 border-b border-line px-5" role="radiogroup" :aria-label="isNext ? t('mist.cmdk.scopeLabel') : t('palette.scopeLabel')" @keydown="onScopeKey">
            <button
              v-for="s in SCOPES"
              :key="s"
              type="button"
              role="radio"
              :aria-checked="scopeNow === s"
              :tabindex="isNext && scopeNow === s ? 0 : -1"
              class="-mb-px inline-flex h-9 cursor-pointer items-center gap-1.5 border-b-2 text-xs font-medium transition-colors"
              :class="scopeNow === s ? 'border-accent text-ink' : 'border-transparent text-ink-faint hover:text-ink-muted'"
              :data-palette-scope="s"
              @mousedown.prevent
              @click="setScope(s)"
            >
              {{ isNext ? t(`mist.cmdk.scope.${s}`) : t(`paletteV80.scope.${s}`) }}
              <span class="tabular text-2xs" :class="scopeNow === s ? 'text-accent-ink' : 'text-ink-faint'">{{ scopeCounts[s] }}</span>
            </button>
          </div>

          <div id="palette-list" ref="list" role="listbox" :aria-label="t('palette.title')" class="ccm-scroll min-h-0 flex-1 overflow-y-auto overscroll-contain px-2 pt-1 pb-3">
            <TranscriptResults
              v-if="inTranscript"
              :query="transcriptQuery ?? ''"
              :groups="transcript.grouped.value.groups"
              :count="transcript.rows.value.length"
              :active="active"
              :status="transcript.status.value"
              :files-done="transcript.filesDone.value"
              :files-total="transcript.filesTotal.value"
              :chat="hasChatView"
              @hover="(i) => (active = i)"
              @choose="chooseTranscript"
            />
            <template v-else>
            <div v-if="!flat.length" class="flex flex-col items-center gap-2 px-6 py-12 text-center">
              <ArtImage name="empty-project-search" class="w-28" />
              <p class="text-sm font-medium" :role="fileNote ? 'status' : undefined">{{ emptyText }}</p>
              <p v-if="!fileNote" class="max-w-[36ch] text-xs text-ink-faint">{{ t('palette.emptyHint') }}</p>
              <button
                v-if="scopeNow !== 'all' && scopeCounts.all"
                type="button"
                class="ccm-btn mt-2"
                @mousedown.prevent
                @click="setScope('all')"
              >
                {{ t('palette.showAll', { n: scopeCounts.all }) }}
              </button>
            </div>
            <div v-for="g in groups" :key="g.key" role="group" :aria-label="g.label" class="pt-3">
              <p class="px-3 pb-1.5 text-2xs font-medium text-ink-faint">{{ g.label }}</p>
              <div class="flex flex-col gap-0.5">
                <template v-for="item in g.items" :key="'more' in item ? `more:${item.more}` : item.id">
                <div
                  v-if="isMore(item)"
                  :id="`palette-opt-${item.index}`"
                  role="option"
                  :data-index="item.index"
                  :aria-selected="item.index === active"
                  class="flex h-9 cursor-pointer items-center gap-3 rounded-inner px-3 text-xs"
                  :class="item.index === active ? 'bg-accent text-on-accent' : 'text-ink-muted'"
                  data-palette-more
                  @mousemove="active = item.index"
                  @click="choose(item, false)"
                >
                  <span class="inline-flex size-7 shrink-0 items-center justify-center" aria-hidden="true">…</span>
                  {{ t('paletteV80.more', { n: item.hidden }) }}
                </div>
                <div
                  v-else
                  :id="`palette-opt-${item.index}`"
                  role="option"
                  :data-index="item.index"
                  :aria-selected="item.index === active"
                  class="relative flex cursor-pointer items-center gap-3 rounded-inner px-3 py-1.5 text-sm"
                  :data-palette-row="item.meta ? 'session' : undefined"
                  :class="[item.index === active ? 'bg-accent text-on-accent' : 'text-ink', isNext ? 'min-h-(--ccm-density-pal-h)' : 'min-h-11']"
                  @mousemove="active = item.index"
                  @click="choose(item, $event.shiftKey)"
                >
                  <span
                    class="inline-flex size-7 shrink-0 items-center justify-center"
                    :class="item.status && item.index === active ? 'rounded-inner bg-surface' : ''"
                    aria-hidden="true"
                  >
                    <StatusIcon v-if="item.status" :status="item.status" :size="16" :animate="false" />
                    <component :is="item.icon" v-else-if="item.icon" :size="16" :class="item.index === active ? 'text-on-accent' : 'text-ink-faint'" />
                  </span>
                  <span class="min-w-0 flex-1">
                    <span class="block truncate"
                      ><template v-for="(p, pi) in parts(item)" :key="pi"
                        ><mark v-if="p.hit" class="bg-transparent font-semibold" :class="item.index === active ? 'text-on-accent' : 'text-accent-ink'">{{ p.text }}</mark
                        ><template v-else>{{ p.text }}</template></template
                      ></span
                    >
                    <span v-if="item.meta" class="mt-0.5 flex min-w-0 items-center gap-2 text-2xs" :class="item.index === active ? 'text-on-accent' : 'text-ink-faint'" data-palette-meta>
                      <span class="min-w-0 truncate">{{ item.meta.reason }}</span>
                      <span v-if="item.meta.project" class="shrink-0 font-medium">{{ item.meta.project }}</span>
                      <span v-if="item.meta.branch" class="max-w-[14ch] shrink truncate">{{ item.meta.branch }}</span>
                      <span v-if="item.meta.model" class="shrink-0">{{ item.meta.model }}</span>
                      <span v-if="isNext && item.meta.ago" class="shrink-0 tabular" data-palette-ago>{{ item.meta.ago }}</span>
                    </span>
                    <span v-else-if="item.sub" class="mt-0.5 block truncate text-2xs" :class="item.index === active ? 'text-on-accent' : 'text-ink-faint'">{{ item.sub }}</span>
                  </span>
                  <span
                    v-if="item.on !== undefined"
                    class="inline-flex shrink-0 items-center gap-1.5 text-xs"
                    :class="item.index === active ? 'text-on-accent' : item.on ? 'text-success' : 'text-ink-faint'"
                  >
                    <span class="size-1.5 rounded-full" :class="item.on ? (item.index === active ? 'bg-on-accent' : 'bg-success') : 'border border-current'" aria-hidden="true" />
                    {{ item.on ? t('palette.on') : t('palette.off') }}
                  </span>
                  <span v-if="!isNext && item.meta?.ago && item.index !== active" class="shrink-0 text-2xs text-ink-faint tabular" data-palette-ago>{{ item.meta.ago }}</span>
                  <span v-if="item.index === active" class="hidden shrink-0 items-center gap-2 text-2xs text-on-accent sm:inline-flex">
                    <span v-if="item.alt" class="inline-flex items-center gap-1"
                      ><AppWindow v-if="item.group === 'sessions'" :size="12" aria-hidden="true" />{{ item.altHint }}
                      <kbd class="rounded-inner bg-on-accent/20 px-1 font-sans">{{ keyCombo(['Shift', 'Enter'], isMac) }}</kbd></span
                    >
                    <kbd class="inline-flex items-center rounded-inner bg-on-accent/20 px-1 py-px"><CornerDownLeft :size="12" aria-hidden="true" /></kbd>
                  </span>
                </div>
                </template>
              </div>
            </div>
            <p v-if="scopeNow === 'files' && files?.truncated && flat.length" class="px-3 pt-3 text-2xs text-ink-faint">{{ t('paletteV80.files.truncated', { n: files.files.length }) }}</p>
            </template>
          </div>

          <div v-if="!isNext" class="hidden flex-wrap items-center gap-x-5 gap-y-1 border-t border-line px-5 py-3 text-2xs text-ink-faint sm:flex">
              <span v-for="h in HINTS" :key="h.key" class="inline-flex items-center gap-1.5">
                <kbd class="rounded-inner bg-fill px-1.5 py-px font-sans text-ink-muted">{{ h.keys }}</kbd>{{ t(`palette.hints.${h.key}`) }}
              </span>
            <span class="ml-auto inline-flex items-center gap-3">
              <button
                v-for="m in MODES"
                :key="m"
                type="button"
                class="inline-flex cursor-pointer items-center gap-1.5 hover:text-ink-muted"
                :data-palette-mode="m"
                @mousedown.prevent
                @click="startMode(m)"
              >
                <kbd class="rounded-inner bg-fill px-1.5 py-px font-sans text-ink-muted">{{ prefixFor(m) }}</kbd>{{ isNext ? t(`mist.cmdk.prefix.${m}`) : t(`paletteV80.prefix.${m}`) }}
              </button>
              <button type="button" class="inline-flex cursor-pointer items-center gap-1.5 hover:text-ink-muted" data-palette-mode="transcript" @mousedown.prevent @click="startTranscript">
                <kbd class="rounded-inner bg-fill px-1.5 py-px font-sans text-ink-muted">{{ TRANSCRIPT_SEARCH_PREFIX.trim() }}</kbd>{{ t('paletteF3.mode') }}
              </button>
            </span>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
  <TranscriptChatDialog :request="transcriptChat" @close="transcriptChat = null" @open-file="openChatFile" />
</template>
