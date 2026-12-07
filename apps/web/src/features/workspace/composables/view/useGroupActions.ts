import { nextTick, ref, watch, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { withViewTransition } from '../../../../core/lib/motion'
import type { MenuEntry } from '../../../../core/lib/menu'
import { isMac } from '../../../../core/lib/platform'
import { useUiStore } from '../../../../core/stores/ui'
import { GROUP_TONES, groupsOf, type GroupMeta, type SplitDir } from '../../lib/splitLayout'
import { useWorkspaceStore } from '../../stores/workspace'
import type { GroupFrame } from '../../components/view/GroupFrames.vue'
import type { TabCtxMenu } from './useTabStrip'

export interface GroupActionsDeps {
  visible: () => boolean
  tabCtx: Ref<TabCtxMenu | null>
  splitActive: (dir?: SplitDir, choice?: undefined, key?: string | null) => void
  openMenu: (split?: { key: string; dir: SplitDir } | null) => Promise<void>
  closePanes: (keys: string[]) => void
  announce: (text: string) => void
}

export function useGroupActions(o: GroupActionsDeps) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  const ui = useUiStore()
  const groupFramesRef = ref<{ startRename: (f: GroupFrame) => void } | null>(null)

  function groupFocusKey(project: string): string | undefined {
    const tab = workspace.activeTab
    const keys = tab ? (groupsOf(tab.root).find((g) => g.project === project)?.keys ?? []) : []
    return workspace.activeKey && keys.includes(workspace.activeKey) ? workspace.activeKey : keys[0]
  }

  function groupAdd(project: string): void {
    const key = groupFocusKey(project)
    if (key) o.splitActive(undefined, undefined, key)
  }

  function groupAddProject(project: string): void {
    const key = groupFocusKey(project)
    if (key) void o.openMenu({ key, dir: 'row' })
  }

  function groupToTab(project: string, name: string): void {
    const tab = workspace.activeTab
    if (!tab) return
    withViewTransition(() => {
      if (workspace.groupToTab(tab.key, project)) o.announce(t('groupsV99.moved', { name }))
    })
  }

  function groupClose(project: string): void {
    const tab = workspace.activeTab
    const keys = tab ? workspace.groupKeys(tab.key, project) : []
    if (keys.length) o.closePanes(keys)
  }

  function addGroupNow(): void {
    const key = workspace.activeKey
    if (key && workspace.tabOf(key)) void o.openMenu({ key, dir: 'row' })
  }
  watch(
    () => ui.addGroupAsk,
    () => {
      if (o.visible() || ui.view === 'workspace') void nextTick(addGroupNow)
    },
  )

  function setGroup(project: string, patch: GroupMeta): boolean {
    const tab = workspace.activeTab
    return !!tab && workspace.setGroupMeta(tab.key, project, patch)
  }

  function groupUnfold(project: string): void {
    withViewTransition(() => setGroup(project, { folded: false }))
    void nextTick(() => groupFocus(project))
  }

  function groupRename(project: string, name: string): void {
    setGroup(project, { name: name.trim() || undefined })
  }

  function showGroupMenu(f: GroupFrame, e: MouseEvent, el: HTMLElement): void {
    const tones = Array.from({ length: GROUP_TONES }, (_, i) => ({ id: `tone:${i}`, label: t(`groupsV99.tones.${i}`) }))
    const entries: MenuEntry[] = [
      { id: 'rename', label: t('groupsV99.rename') },
      { id: 'colour', label: t('groupsV99.colour'), children: [{ id: 'tone:auto', label: t('groupsV99.colourAuto') }, { separator: true }, ...tones] },
      { id: f.folded ? 'unfold' : 'fold', label: f.folded ? t('groupsV99.unfold', { name: f.name }) : t('groupsV99.fold') },
      { separator: true },
      { id: 'add', label: t('groupsV99.newSession', { name: f.name }) },
      { id: 'add-project', label: t('groupsV99.addProject', { name: f.name }), shortcut: isMac ? '⌃⌥G' : 'Ctrl+Alt+G' },
      { id: 'to-tab', label: t('groupsV99.toTab', { name: f.name }) },
      { separator: true },
      { id: 'close', label: t('groupsV99.close', { name: f.name }) },
    ]
    o.tabCtx.value = {
      at: new DOMRect(e.clientX, e.clientY, 0, 0),
      trigger: el,
      label: t('groupsV99.menu', { name: f.name }),
      entries,
      pick: (id) => pickGroupAction(id, f),
    }
  }

  function pickGroupAction(id: string, f: GroupFrame): void {
    o.tabCtx.value = null
    if (id.startsWith('tone:')) {
      const n = id.slice(5)
      setGroup(f.project, { tone: n === 'auto' ? undefined : Number(n) })
      return
    }
    switch (id) {
      case 'rename':
        void nextTick(() => groupFramesRef.value?.startRename(f))
        break
      case 'fold':
        withViewTransition(() => {
          if (setGroup(f.project, { folded: true })) o.announce(t('groupsV99.folded', { name: f.name }))
          else o.announce(t('groupsV99.lastOpen'))
        })
        break
      case 'unfold':
        groupUnfold(f.project)
        break
      case 'add':
        groupAdd(f.project)
        break
      case 'add-project':
        groupAddProject(f.project)
        break
      case 'to-tab':
        groupToTab(f.project, f.name)
        break
      case 'close':
        groupClose(f.project)
        break
    }
  }

  function groupFocus(project: string): void {
    const key = groupFocusKey(project)
    if (key) workspace.activate(key)
  }


  return { groupFramesRef, groupAdd, groupAddProject, groupToTab, groupClose, addGroupNow, groupUnfold, groupRename, showGroupMenu, groupFocus }
}

export type GroupActionsApi = ReturnType<typeof useGroupActions>
