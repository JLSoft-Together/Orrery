import { nextTick, ref, watch, type ComputedRef, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { withViewTransition } from '../../../../core/lib/motion'
import { useTipsStore } from '@features/update'
import { folderName } from '../../../rail/lib/sidebarRows'
import type { Box, SplitDir } from '../../lib/splitLayout'
import type { ResumeItem } from '../../lib/launcher'
import { MIN_PANE } from '../../lib/splitLayout'
import { useWorkspaceStore, type PaneSpec, type SplitChoice } from '../../stores/workspace'

export interface LaunchMenuDeps {
  visible: () => boolean
  layoutBoxes: ComputedRef<Map<string, Box>>
  canvasSize: Ref<{ w: number; h: number }>
  paneGroup: (key: string) => string | undefined
  announce: (text: string) => void
}

type PickerRef = { focusFirst: () => void } | null

export function useLaunchMenu(o: LaunchMenuDeps) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  const tips = useTipsStore()

  const menuOpen = ref(false)
  const splitTarget = ref<{ key: string; dir: SplitDir } | null>(null)
  watch(menuOpen, (open) => {
    if (!open) splitTarget.value = null
  })
  const menuAlignRight = ref(false)
  const menuTrigger = ref<HTMLButtonElement | null>(null)
  const menu = ref<HTMLElement | null>(null)
  const menuPicker = ref<PickerRef>(null)
  const emptyPicker = ref<PickerRef>(null)

  function launch(cwd: string | undefined): void {
    if (splitTarget.value) {
      if (cwd) splitInto(cwd)
      return
    }
    closeMenu(false)
    workspace.launch(workspace.preset, cwd)
  }

  async function openMenu(split: { key: string; dir: SplitDir } | null = null): Promise<void> {
    // No tabs: the picker is already on screen, inline in the empty state.
    if (!workspace.tabs.length) return emptyPicker.value?.focusFirst()
    splitTarget.value = split
    // Left-aligned under the "+" like a browser, unless that would run off the right edge.
    const r = menuTrigger.value?.getBoundingClientRect()
    menuAlignRight.value = !!r && r.left + 380 > window.innerWidth - 12
    menuOpen.value = true
    await nextTick()
    menuPicker.value?.focusFirst()
  }

  /** Double-click on the empty strip after the "+" opens a new tab, as in a browser. */
  function onStripDblClick(e: MouseEvent): void {
    if (e.target === e.currentTarget) void openMenu()
  }

  function closeMenu(focusTrigger = true): void {
    if (!menuOpen.value) return
    menuOpen.value = false
    if (focusTrigger) menuTrigger.value?.focus()
  }

  function onPlusClick(): void {
    if (menuOpen.value) return closeMenu()
    tips.mouse('newTab')
    void openMenu()
  }

  function onFocusOut(e: FocusEvent): void {
    const next = e.relatedTarget as Node | null
    if (next && !menu.value?.contains(next) && !menuTrigger.value?.contains(next)) closeMenu(false)
  }

  function onOutside(e: PointerEvent): void {
    const target = e.target as Node
    if (!menu.value?.contains(target) && !menuTrigger.value?.contains(target)) closeMenu(false)
  }

  watch(menuOpen, (open) => {
    if (open) document.addEventListener('pointerdown', onOutside, true)
    else document.removeEventListener('pointerdown', onOutside, true)
  })
  watch(
    () => workspace.tabs.length,
    (n) => {
      if (!n) menuOpen.value = false
    },
  )
  watch(
    () => o.visible(),
    (shown) => {
      if (!shown) menuOpen.value = false
    },
  )

  /** Splits along the longer side unless told otherwise; refuses when the halves would be too small to use. */
  function splitActive(dir?: SplitDir, choice?: SplitChoice, key = workspace.activeKey): void {
    const box = key ? o.layoutBoxes.value.get(key) : undefined
    if (!key || !box) return
    const w = box.w * o.canvasSize.value.w
    const h = box.h * o.canvasSize.value.h
    const fits = (d: SplitDir): boolean => (d === 'row' ? w / 2 >= MIN_PANE.w : h / 2 >= MIN_PANE.h)
    const want: SplitDir = dir ?? (w >= h * 1.4 ? 'row' : 'col')
    const other: SplitDir = want === 'row' ? 'col' : 'row'
    const chosen = fits(want) ? want : !dir && fits(other) ? other : null
    if (choice === 'project') {
      if (chosen) void openMenu({ key, dir: chosen })
      return
    }
    const spec: PaneSpec | undefined = !choice ? undefined : choice === 'browser' ? { kind: 'browser', url: '' } : { kind: 'term', preset: choice }
    if (chosen) withViewTransition(() => workspace.split(key, chosen, spec))
  }

  function splitInto(cwd: string, resume?: string): void {
    const target = splitTarget.value
    closeMenu(false)
    if (!target || !workspace.tabOf(target.key)) return
    withViewTransition(() => {
      const pane = workspace.split(target.key, target.dir, { kind: 'term', preset: workspace.preset }, { cwd, resume })
      if (!pane) return
      const grouped = !!o.paneGroup(pane.key) && o.paneGroup(pane.key) !== o.paneGroup(target.key)
      o.announce(t(grouped ? 'groupsV99.added' : 'splitV97.opened', { name: folderName(cwd) }))
    })
  }

  function resumeInto(item: ResumeItem): void {
    if (splitTarget.value) splitInto(item.cwd, item.id)
  }

  function disposeMenu(): void {
    document.removeEventListener('pointerdown', onOutside, true)
  }

  return {
    menuOpen,
    splitTarget,
    menuAlignRight,
    menuTrigger,
    menu,
    menuPicker,
    emptyPicker,
    launch,
    openMenu,
    onStripDblClick,
    closeMenu,
    onPlusClick,
    onFocusOut,
    splitActive,
    resumeInto,
    disposeMenu,
  }
}

export type LaunchMenuApi = ReturnType<typeof useLaunchMenu>
