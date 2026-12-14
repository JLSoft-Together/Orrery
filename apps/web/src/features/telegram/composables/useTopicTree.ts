import { computed, inject, ref, watch, type InjectionKey } from 'vue'
import { useI18n } from 'vue-i18n'
import { useTelegramStore } from '../stores/telegram'
import { useTelegramPanel } from './useTelegramPanel'
import type { SessionLink, Target, TopicGroup, TopicMap } from './useTopicMap'

type DragItem = { kind: 'project'; project: string; name: string } | { kind: 'session'; route: SessionLink }
interface TreeTopic extends Target {
  key: string
  name: string
  group: TopicGroup | null
}
interface TreeChat {
  chatId: string
  title: string
  admin: boolean | null
  topics: TreeTopic[]
  linked: number
  total: number
}

export function createTopicTree(map: TopicMap) {
  const { t } = useI18n()
  const tg = useTelegramStore()
  const { setFail } = useTelegramPanel()
  const { shownGroups, chatTitle, topicName, topicQuery, topicFilter, routes, moved, placeName } = map

  const dragging = ref<DragItem | null>(null)
  const dropOver = ref<string | null>(null)
  const UNLINK = 'unlink' as const
  const targetKey = (x: Target): string => `${x.chatId}:${x.threadId}`
  const filtering = computed(() => !!topicQuery.value.trim() || topicFilter.value !== 'all')
  const readPref = (key: string): string | null => {
    try {
      return localStorage.getItem(key)
    } catch {
      return null
    }
  }
  const writePref = (key: string, value: string): void => {
    try {
      localStorage.setItem(key, value)
    } catch {
      // per-viewer convenience only
    }
  }
  const hideEmpty = ref(readPref('ccm.telegram.hideEmpty') === '1')
  watch(hideEmpty, (v) => writePref('ccm.telegram.hideEmpty', v ? '1' : '0'))
  const collapsed = ref<string[]>((() => {
    try {
      const v = JSON.parse(readPref('ccm.telegram.collapsed') ?? '[]') as unknown
      return Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string').slice(0, 50) : []
    } catch {
      return []
    }
  })())
  watch(collapsed, (v) => writePref('ccm.telegram.collapsed', JSON.stringify(v)))
  const isCollapsed = (chatId: string): boolean => collapsed.value.includes(chatId)
  const toggleChat = (chatId: string): void => {
    collapsed.value = isCollapsed(chatId) ? collapsed.value.filter((x) => x !== chatId) : [...collapsed.value, chatId]
  }
  const expandChat = (chatId: string): void => {
    if (isCollapsed(chatId)) collapsed.value = collapsed.value.filter((x) => x !== chatId)
  }
  const topicRank = (x: TreeTopic): number => (x.group?.gone || x.group?.broken ? 0 : x.group ? 1 : 2)
  // Group › topic tree: every scanned topic shows, so the whole layout is visible and any topic is a drop target.
  const tree = computed((): TreeChat[] => {
    const shown = new Map(shownGroups.value.map((g) => [g.key, g]))
    const chats = new Map<string, Omit<TreeChat, 'linked' | 'total'>>()
    for (const c of tg.chats ?? []) {
      const list = [{ threadId: null as number | null, name: t('telegram.general') }, ...c.topics.map((x) => ({ threadId: x.threadId as number | null, name: x.name }))]
      chats.set(c.chatId, {
        chatId: c.chatId,
        title: c.title,
        admin: c.botAdmin,
        topics: list.map((x) => {
          const key = `${c.chatId}:${x.threadId}`
          return { key, chatId: c.chatId, threadId: x.threadId, name: x.name, group: shown.get(key) ?? null }
        }),
      })
    }
    for (const g of shownGroups.value) {
      let c = chats.get(g.chatId)
      if (!c) chats.set(g.chatId, (c = { chatId: g.chatId, title: chatTitle(g.chatId), admin: null, topics: [] }))
      if (!c.topics.some((x) => x.key === g.key)) c.topics.push({ key: g.key, chatId: g.chatId, threadId: g.threadId, name: g.where.split(' › ').pop() || topicName(g), group: g })
    }
    const q = topicFilter.value === 'all' ? topicQuery.value.trim().toLowerCase() : ''
    const nameHit = (c: { title: string }, x: TreeTopic): boolean => !!q && (x.name.toLowerCase().includes(q) || c.title.toLowerCase().includes(q))
    return [...chats.values()]
      .map((c) => {
        const topics = c.topics.filter((x) => x.group || (!filtering.value && !hideEmpty.value) || nameHit(c, x)).sort((a, b) => topicRank(a) - topicRank(b))
        return { ...c, topics, linked: c.topics.filter((x) => x.group).length, total: c.topics.length }
      })
      .filter((c) => c.topics.length || (!filtering.value && !hideEmpty.value))
  })
  const allCollapsed = computed(() => tree.value.length > 0 && tree.value.every((c) => isCollapsed(c.chatId)))
  const collapseAll = (): void => {
    collapsed.value = allCollapsed.value ? [] : tree.value.map((c) => c.chatId)
  }
  const dragLinked = computed(() => {
    const d = dragging.value
    return !!d && (d.kind === 'session' || routes.value.some((r) => r.project === d.project))
  })

  let dragTimer: ReturnType<typeof setTimeout> | null = null
  // Chromium drops a drag whose source moves during dragstart, so the strip and row styles change a frame later.
  function onDragStart(e: DragEvent, item: DragItem): void {
    if (e.dataTransfer) {
      e.dataTransfer.effectAllowed = 'move'
      e.dataTransfer.setData('text/plain', item.kind === 'project' ? item.name : item.route.name)
    }
    if (dragTimer) clearTimeout(dragTimer)
    dragTimer = setTimeout(() => {
      dragTimer = null
      dragging.value = item
    }, 0)
  }
  function onDragEnd(): void {
    if (dragTimer) clearTimeout(dragTimer)
    dragTimer = null
    dragging.value = null
    dropOver.value = null
  }
  function onDragOver(e: DragEvent, key: string): void {
    if (!dragging.value) return
    e.preventDefault()
    if (e.dataTransfer) e.dataTransfer.dropEffect = 'move'
    dropOver.value = key
  }
  function onDragLeave(e: DragEvent, key: string): void {
    const into = e.relatedTarget as Node | null
    if (dropOver.value === key && !(into && (e.currentTarget as HTMLElement).contains(into))) dropOver.value = null
  }
  async function onDrop(e: DragEvent, to: Target | typeof UNLINK): Promise<void> {
    e.preventDefault()
    const d = dragging.value
    onDragEnd()
    if (!d) return
    if (d.kind === 'project') {
      const prev = routes.value.find((r) => r.project === d.project)
      if (to !== UNLINK && prev && targetKey(prev) === targetKey(to)) return
      const back = () => (prev ? tg.routeSet({ project: prev.project, chatId: prev.chatId, threadId: prev.threadId, label: prev.label || d.name }) : tg.routeRemove(d.project))
      const res = to === UNLINK ? (prev ? await tg.routeRemove(d.project) : null) : await tg.routeSet({ project: d.project, chatId: to.chatId, threadId: to.threadId, label: prev?.label || d.name })
      if (res && !setFail(res)) moved(to === UNLINK ? t('telegram.drag.unlinked', { name: d.name }) : t('telegram.drag.moved', { name: d.name, topic: placeName(to) }), back)
      return
    }
    const r = d.route
    if (to !== UNLINK && targetKey(r) === targetKey(to)) return
    const back = () => tg.sessionRouteSet({ session: r.session, name: r.name, project: r.project, chatId: r.chatId, threadId: r.threadId, keep: !!r.keep })
    const res = to === UNLINK ? await tg.sessionRouteRemove(r.session) : await tg.sessionRouteSet({ session: r.session, name: r.name, project: r.project, chatId: to.chatId, threadId: to.threadId, keep: !!r.keep })
    if (!setFail(res)) moved(to === UNLINK ? t('telegram.drag.unlinked', { name: r.name }) : t('telegram.drag.moved', { name: r.name, topic: placeName(to) }), back)
  }

  return { dragging, dropOver, UNLINK, filtering, hideEmpty, isCollapsed, toggleChat, expandChat, tree, allCollapsed, collapseAll, dragLinked, onDragStart, onDragEnd, onDragOver, onDragLeave, onDrop }
}

export type TopicTree = ReturnType<typeof createTopicTree>
export const TOPIC_TREE: InjectionKey<TopicTree> = Symbol('telegram-topic-tree')

export function useTopicTree(): TopicTree {
  const tree = inject(TOPIC_TREE, null)
  if (!tree) throw new Error('telegram topic tree missing')
  return tree
}
