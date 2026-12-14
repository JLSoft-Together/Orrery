import { computed, inject, provide, ref, type InjectionKey } from 'vue'
import { useI18n } from 'vue-i18n'
import { isSessionId, parseTopicLink, type TelegramChat, type TelegramError, type TelegramRoute, type TelegramSessionRoute, type TelegramTopic } from '@ccm/shared'
import { desktop } from '../../../core/lib/desktop'
import { openExternal } from '../../../core/lib/preview'
import { projectChoices, projectLabel, suggestTopic, suggestTopics, topicText, topicUrl } from '../lib/telegram'
import { useTelegramStore } from '../stores/telegram'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { useToastsStore } from '../../../core/stores/toasts'
import { useUiStore } from '../../../core/stores/ui'
import { isTerm, useWorkspaceStore, workCwd } from '../../workspace/stores/workspace'
import { agentLive } from './useTelegramInbound'
import { usePaneInfo } from '../../workspace/composables/usePaneInfo'
import { useSessionLive, type SessionLive } from './useTelegramLinks'
import { useTelegramPanel } from './useTelegramPanel'
import { createTopicTree, TOPIC_TREE } from './useTopicTree'

export interface Target {
  chatId: string
  threadId: number | null
}
export type SessionLink = TelegramSessionRoute & { pane?: string; live: SessionLive | null }
export interface TopicGroup {
  key: string
  chatId: string
  threadId: number | null
  where: string
  broken: boolean
  /** Signed-in scan lists every topic, so a topic missing from it is gone (deleted). */
  gone: boolean
  lastSentAt?: number
  lastError?: TelegramError
  projects: TelegramRoute[]
  sessions: SessionLink[]
}
export type TopicFilter = 'all' | 'waiting' | 'broken' | 'open' | 'closed'
interface Unrouted {
  project: string
  sessions: { key: string; name: string; live: SessionLive }[]
  suggest: TelegramTopic | null
}

function createTopicMap() {
  const { t } = useI18n()
  const tg = useTelegramStore()
  const terminals = useTerminalsStore()
  const workspace = useWorkspaceStore()
  const ui = useUiStore()
  const toasts = useToastsStore()
  const { note, say, setFail } = useTelegramPanel()
  const state = computed(() => tg.state)

  const chatOptions = computed(() => (tg.chats ?? []).map((c) => ({ value: c.chatId, label: c.title })))
  const pickChat = (id: string | null): void => {
    tg.chatId = id
  }

  const topicName = (r: Pick<TelegramRoute, 'chatId' | 'threadId'>): string => {
    if (r.threadId === null) return t('telegram.general')
    const name = tg.chats?.find((c) => c.chatId === r.chatId)?.topics.find((x) => x.threadId === r.threadId)?.name
    return name ?? t('telegram.topicUnknown', { id: r.threadId })
  }
  const chatTitle = (id: string): string => tg.chats?.find((c) => c.chatId === id)?.title ?? id
  // Who already uses each topic, so a picker shows it before a session takes a topic over.
  const topicUsers = computed(() => {
    const m = new Map<string, string[]>()
    const add = (r: { chatId: string; threadId: number | null }, name: string) => {
      const key = `${r.chatId}:${r.threadId}`
      m.set(key, [...(m.get(key) ?? []), name])
    }
    for (const r of state.value?.routes ?? []) add(r, r.label || projectLabel(r.project))
    for (const r of state.value?.sessionRoutes ?? []) add(r, r.name)
    return m
  })
  const usersHint = (chatId: string, threadId: number | null): string | undefined => topicUsers.value.get(`${chatId}:${threadId}`)?.join(', ')
  const topicOptions = (c: TelegramChat | null) =>
    c
      ? [
          { value: null as number | null, label: t('telegram.general'), hint: usersHint(c.chatId, null) },
          ...c.topics.map((x) => ({ value: x.threadId as number | null, label: x.name, hint: usersHint(c.chatId, x.threadId) })),
        ]
      : []
  const chatTopicOptions = computed(() => topicOptions(tg.chat))

  const routes = computed(() => state.value?.routes ?? [])
  const routeName = (r: TelegramRoute): string => r.label || projectLabel(r.project)

  const PICK = '\u0000pick'
  const known = computed(() =>
    projectChoices(
      [...terminals.list.map((x) => x.cwd), ...workspace.panes.map((p) => (isTerm(p) ? workCwd(p) : p.cwd)), ...workspace.recentDirs],
      routes.value.map((r) => r.project),
    ),
  )
  const picked = ref<string | null>(null)
  const canPickFolder = typeof desktop?.pickFolder === 'function'
  const projectOptions = computed(() => {
    const list = [...known.value, ...(picked.value && !known.value.includes(picked.value) ? [picked.value] : [])]
    return [...list.map((d) => ({ value: d as string | null, label: projectLabel(d), hint: d })), ...(canPickFolder ? [{ value: PICK as string | null, label: t('telegram.projectFolder') }] : [])]
  })
  const newProject = ref<string | null>(null)
  const newTopic = ref<number | null>(null)

  function setNewProject(dir: string | null): void {
    newProject.value = dir
    const hint = dir && tg.chat ? suggestTopic(freeTopics.value, projectLabel(dir)) : null
    if (hint) newTopic.value = hint.threadId
  }

  async function chooseProject(v: string | null): Promise<void> {
    if (v !== PICK) return setNewProject(v)
    const dir = await desktop?.pickFolder(newProject.value ?? workspace.recentDirs[0])
    if (!dir) return
    picked.value = dir
    setNewProject(dir)
  }

  async function addRoute(): Promise<void> {
    const project = newProject.value
    if (!project || !tg.chat) return
    const res = await tg.routeSet({ project, chatId: tg.chat.chatId, threadId: newTopic.value, label: projectLabel(project) })
    if (setFail(res)) return
    note.value = null
    newProject.value = null
    newTopic.value = null
  }

  async function moveRoute(r: TelegramRoute, threadId: number | null): Promise<void> {
    if (!tg.chat) return
    setFail(await tg.routeSet({ project: r.project, chatId: tg.chat.chatId, threadId, label: r.label || projectLabel(r.project) }))
  }

  const creating = ref<string | null>(null)
  async function createTopic(project: string): Promise<void> {
    creating.value = project
    const res = await tg.createTopic(project, projectLabel(project))
    creating.value = null
    if (!res.ok) {
      say(res.error === 'invalid-project' ? t('telegram.setError.invalid-project') : t(`telegram.error.${res.error}`), true)
      return
    }
    say(t('telegram.created', { name: res.topic.name }))
    if (newProject.value === project) {
      newProject.value = null
      newTopic.value = null
    }
  }

  async function removeRoute(project: string): Promise<void> {
    if (!setFail(await tg.routeRemove(project))) note.value = null
  }

  const liveOf = useSessionLive()
  const sessionLinks = computed((): SessionLink[] =>
    (state.value?.sessionRoutes ?? []).map((r) => {
      const live = liveOf(r.session)
      return { ...r, pane: live?.pane.key, live }
    }),
  )
  const closedLinks = computed(() => sessionLinks.value.filter((r) => !r.pane))
  const topicRows = computed(() => (state.value?.routes.length ?? 0) + sessionLinks.value.length)
  const scannedTopics = computed(() => (tg.chats ?? []).reduce((n, c) => n + c.topics.length, 0))
  const whereText = (r: { chatId: string; threadId: number | null; where?: string }): string => r.where ?? (tg.chats ? `${chatTitle(r.chatId)}, ${topicName(r)}` : topicText(r, t('telegram.general')))
  const inChat = (r: { chatId: string }): boolean => !!tg.chat && r.chatId === tg.chat.chatId

  const topicGone = (r: { chatId: string; threadId: number | null }): boolean => {
    if (r.threadId === null || !state.value?.userAccount || !tg.fresh) return false
    const c = tg.chats?.find((x) => x.chatId === r.chatId)
    return !!c && !c.topics.some((x) => x.threadId === r.threadId)
  }

  // One block per topic, so a topic shared by a project and a session (the session wins) shows up in one place.
  const topicGroups = computed((): TopicGroup[] => {
    const groups = new Map<string, TopicGroup>()
    const at = (r: { chatId: string; threadId: number | null; where?: string; broken?: boolean; lastSentAt?: number; lastError?: TelegramError }): TopicGroup => {
      const key = `${r.chatId}:${r.threadId}`
      let g = groups.get(key)
      if (!g) groups.set(key, (g = { key, chatId: r.chatId, threadId: r.threadId, where: whereText(r), broken: false, gone: topicGone(r), projects: [], sessions: [] }))
      if (r.broken) g.broken = true
      if (r.lastSentAt && r.lastSentAt > (g.lastSentAt ?? 0)) g.lastSentAt = r.lastSentAt
      if (r.lastError) g.lastError = r.lastError
      return g
    }
    for (const r of routes.value) at(r).projects.push(r)
    for (const r of sessionLinks.value) at(r).sessions.push(r)
    return [...groups.values()]
  })

  const topicQuery = ref('')
  const topicFilter = ref<TopicFilter>('all')
  const asking = (r: SessionLink): boolean => r.live?.state === 'asked'
  // Waiting / broken / closed only show up while something is in them, so the bar stays short.
  const topicFilterOptions = computed(() => {
    const n: Record<TopicFilter, number> = {
      all: topicGroups.value.length,
      waiting: sessionLinks.value.filter(asking).length,
      broken: topicGroups.value.filter((g) => g.broken || g.gone).length,
      open: sessionLinks.value.length - closedLinks.value.length,
      closed: closedLinks.value.length,
    }
    return (['all', 'waiting', 'broken', 'open', 'closed'] as const)
      .filter((v) => v === 'all' || v === 'open' || n[v] > 0 || topicFilter.value === v)
      .map((v) => ({ value: v, label: n[v] && v !== 'all' ? `${t(`telegram.topicMap.filter.${v}`)} ${n[v]}` : t(`telegram.topicMap.filter.${v}`) }))
  })
  // A broken topic goes first: it is the one that needs a fix.
  const shownGroups = computed((): TopicGroup[] => {
    const q = topicQuery.value.trim().toLowerCase()
    const f = topicFilter.value
    const hit = (v: string) => !q || v.toLowerCase().includes(q)
    return topicGroups.value
      .flatMap((g) => {
        if (f === 'broken' && !g.broken && !g.gone) return []
        const all = hit(g.where)
        const projects = f === 'open' || f === 'closed' || f === 'waiting' ? [] : g.projects.filter((r) => all || hit(routeName(r)) || hit(r.project))
        const sessions = g.sessions.filter((r) => (f !== 'open' || !!r.pane) && (f !== 'closed' || !r.pane) && (f !== 'waiting' || asking(r)) && (all || hit(r.name) || hit(r.project)))
        return projects.length || sessions.length ? [{ ...g, projects, sessions }] : []
      })
      .sort((a, b) => Number(b.broken || b.gone) - Number(a.broken || a.gone))
  })

  const { sessionOf, labelOf } = usePaneInfo()
  const dirKey = (d: string): string => d.replace(/[\\/]+$/, '').toLowerCase()
  const sameOrUnder = (dir: string, root: string): boolean => {
    const d = dirKey(dir)
    const r = dirKey(root)
    return d === r || d.startsWith(`${r}\\`) || d.startsWith(`${r}/`)
  }
  // One project, one topic: running projects that report nowhere yet, each with the topic named like it when there is one.
  const unrouted = computed((): Unrouted[] => {
    const linked = new Set((state.value?.sessionRoutes ?? []).map((r) => r.session))
    const byDir = new Map<string, Unrouted>()
    for (const p of workspace.panes) {
      if (!isTerm(p) || !isSessionId(p.agentSessionId) || !agentLive(p)) continue
      const session = p.agentSessionId.toLowerCase()
      const project = workCwd(p)
      const live = liveOf(session)
      if (linked.has(session) || !project || !live || routes.value.some((r) => sameOrUnder(project, r.project))) continue
      let u = byDir.get(dirKey(project))
      if (!u) byDir.set(dirKey(project), (u = { project, sessions: [], suggest: tg.chat ? suggestTopic(freeTopics.value, projectLabel(project)) : null }))
      u.sessions.push({ key: p.key, name: sessionOf(p) ? labelOf(p) : workspace.tabOf(p.key)?.name || projectLabel(project), live })
    }
    return [...byDir.values()]
  })
  const freeTopics = computed(() => (tg.chat?.topics ?? []).filter((x) => !usersHint(tg.chat!.chatId, x.threadId)))
  const GENERAL = 'general'
  const pickTopicOptions = computed(() => chatTopicOptions.value.map((o) => ({ ...o, value: o.value === null ? GENERAL : String(o.value) })))
  async function routeProject(project: string, threadId: number | null): Promise<void> {
    if (!tg.chat) return
    if (!setFail(await tg.routeSet({ project, chatId: tg.chat.chatId, threadId, label: projectLabel(project) }))) note.value = null
  }
  const bulkSuggest = computed(() => (tg.chat ? suggestTopics(unrouted.value, freeTopics.value, (u) => projectLabel(u.project)) : []))
  const bulkBusy = ref(false)
  async function routeAllSuggested(): Promise<void> {
    const chat = tg.chat
    if (!chat || bulkBusy.value) return
    bulkBusy.value = true
    const done: string[] = []
    for (const { project, topic } of bulkSuggest.value) {
      const res = await tg.routeSet({ project: project.project, chatId: chat.chatId, threadId: topic.threadId, label: projectLabel(project.project) })
      if (setFail(res)) break
      done.push(project.project)
    }
    bulkBusy.value = false
    if (done.length) moved(t('telegram.unrouted.allDone', { n: done.length }, done.length), async () => {
      for (const d of done) await tg.routeRemove(d)
    })
  }

  // A topic deleted in Telegram: offer the free topic named like the project in the same group.
  const goneFix = (g: TopicGroup): { route: TelegramRoute; topic: TelegramTopic } | null => {
    const route = g.projects[0]
    const c = tg.chats?.find((x) => x.chatId === g.chatId)
    if (!g.gone || !route || !c) return null
    const topic = suggestTopic(c.topics.filter((x) => !usersHint(c.chatId, x.threadId)), routeName(route))
    return topic ? { route, topic } : null
  }
  async function applyGoneFix(g: TopicGroup): Promise<void> {
    const fix = goneFix(g)
    if (!fix) return
    const { route: r, topic } = fix
    const res = await tg.routeSet({ project: r.project, chatId: r.chatId, threadId: topic.threadId, label: r.label || routeName(r) })
    if (!setFail(res)) moved(t('telegram.drag.moved', { name: routeName(r), topic: topic.name }), () => tg.routeSet({ project: r.project, chatId: r.chatId, threadId: r.threadId, label: r.label || routeName(r) }))
  }
  const openTopic = (x: Target): void => {
    const url = topicUrl(x.chatId, x.threadId)
    if (url) void openExternal(url)
  }
  function moved(text: string, undo: () => Promise<unknown>): void {
    toasts.push({ id: 'tg-move', kind: 'undo', text, timeoutMs: 6000, actions: [{ label: t('telegram.drag.undo'), primary: true, run: () => void undo() }] })
  }
  const placeName = (x: Target): string => (x.threadId === null ? t('telegram.general') : (tg.chats?.find((c) => c.chatId === x.chatId)?.topics.find((y) => y.threadId === x.threadId)?.name ?? topicName(x)))
  async function moveSession(r: SessionLink, threadId: number | null): Promise<void> {
    if (!tg.chat) return
    setFail(await tg.sessionRouteSet({ session: r.session, name: r.name, project: r.project, chatId: tg.chat.chatId, threadId }))
  }

  async function setKeep(r: SessionLink): Promise<void> {
    setFail(await tg.sessionRouteSet({ session: r.session, name: r.name, project: r.project, chatId: r.chatId, threadId: r.threadId, keep: !r.keep }))
  }

  async function removeClosed(): Promise<void> {
    for (const r of closedLinks.value) if (setFail(await tg.sessionRouteRemove(r.session))) return
    note.value = null
  }

  function showSession(pane: string): void {
    workspace.activate(pane)
    ui.setView('workspace')
    ui.settingsOpen = false
  }

  async function removeSessionLink(session: string): Promise<void> {
    if (!setFail(await tg.sessionRouteRemove(session))) note.value = null
  }

  const link = ref('')
  const parsedLink = computed(() => (link.value.trim() ? parseTopicLink(link.value) : null))
  const linkView = computed(() => {
    if (!link.value.trim()) return null
    const p = parsedLink.value
    return p ? { ok: true, text: t('telegram.linkOk', { chat: p.chatId, topic: p.threadId === null ? t('telegram.general') : `#${p.threadId}` }) } : { ok: false, text: t('telegram.linkBad') }
  })

  async function addByLink(): Promise<void> {
    const project = newProject.value
    if (!project || !parsedLink.value) return
    const res = await tg.routeSet({ project, link: link.value.trim(), label: projectLabel(project) })
    if (setFail(res)) return
    note.value = null
    link.value = ''
    newProject.value = null
  }
  const scanError = ref<string | null>(null)
  async function scan(): Promise<void> {
    scanError.value = null
    const res = await tg.discover()
    if (!res.ok) scanError.value = t(`telegram.error.${res.error}`)
  }
  async function topicsForAll(): Promise<number> {
    const chat = tg.chat
    if (!chat || bulkBusy.value) return 0
    bulkBusy.value = true
    let n = 0
    try {
      const picks = new Map(bulkSuggest.value.map((x) => [x.project.project, x.topic.threadId]))
      for (const u of [...unrouted.value]) {
        const thread = picks.get(u.project)
        if (thread !== undefined) {
          if (setFail(await tg.routeSet({ project: u.project, chatId: chat.chatId, threadId: thread, label: projectLabel(u.project) }))) break
          n++
        } else if (chat.canManageTopics) {
          const res = await tg.createTopic(u.project, projectLabel(u.project))
          if (!res.ok) {
            say(res.error === 'invalid-project' ? t('telegram.setError.invalid-project') : t(`telegram.error.${res.error}`), true)
            break
          }
          n++
        }
      }
    } finally {
      bulkBusy.value = false
    }
    return n
  }

  return {
    chatOptions, pickChat, topicName, chatTitle, usersHint, topicOptions, chatTopicOptions, routes, routeName, projectOptions, newProject, newTopic, chooseProject, addRoute, moveRoute,
    creating, createTopic, removeRoute, sessionLinks, closedLinks, topicRows, scannedTopics, inChat, topicGroups, topicQuery, topicFilter, topicFilterOptions, shownGroups,
    unrouted, freeTopics, GENERAL, pickTopicOptions, routeProject, bulkSuggest, bulkBusy, routeAllSuggested, goneFix, applyGoneFix, openTopic, moved, placeName,
    moveSession, setKeep, removeClosed, showSession, removeSessionLink, link, parsedLink, linkView, addByLink, topicsForAll, scan, scanError,
  }
}

export type TopicMap = ReturnType<typeof createTopicMap>
const KEY: InjectionKey<TopicMap> = Symbol('telegram-topic-map')

export function provideTopicMap(): TopicMap {
  const map = createTopicMap()
  provide(TOPIC_TREE, createTopicTree(map))
  provide(KEY, map)
  return map
}

export function useTopicMap(): TopicMap {
  const map = inject(KEY, null)
  if (!map) throw new Error('telegram topic map missing')
  return map
}
