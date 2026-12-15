import { computed, ref, watch } from 'vue'
import { withViewTransition } from '../../../../core/lib/motion'
import { clampSideWidth, readSideWidth, SIDE_DEFAULT, SIDE_MAX, writeSideWidth } from '../../../rail/lib/sideWidth'

const SIDEBAR_KEY = 'ccm.workspace.sidebar'

/** Closed sidebar = the rail's avatar column; below SIDE_NARROW run badges in project headers shrink to icons. */
export const RAIL_COLUMN_W = 52
export const SIDE_NARROW = 264

function readFlag(key: string): boolean {
  try {
    return localStorage.getItem(key) !== '0'
  } catch {
    return true
  }
}

function persistFlag(key: string, open: boolean): void {
  try {
    localStorage.setItem(key, open ? '1' : '0')
  } catch {
    // preference only
  }
}

export function useSidePanels() {
  const sidebarOpen = ref(readFlag(SIDEBAR_KEY))
  const toggleSidebar = (): void => withViewTransition(() => (sidebarOpen.value = !sidebarOpen.value))
  watch(sidebarOpen, (open) => persistFlag(SIDEBAR_KEY, open))

  const sideWidthPref = ref(readSideWidth())
  const viewportW = ref(window.innerWidth)
  const sideWidth = computed(() => clampSideWidth(sideWidthPref.value, viewportW.value))
  const sideMax = computed(() => clampSideWidth(SIDE_MAX, viewportW.value))
  const sideDragging = ref(false)

  function onViewportResize(): void {
    viewportW.value = window.innerWidth
  }
  function resizeSide(px: number): void {
    sideWidthPref.value = clampSideWidth(px, viewportW.value)
  }
  function resetSide(): void {
    sideWidthPref.value = SIDE_DEFAULT
    writeSideWidth(SIDE_DEFAULT)
  }
  const commitSide = (): void => writeSideWidth(sideWidthPref.value)

  return {
    sidebarOpen,
    toggleSidebar,
    sideWidth,
    sideMax,
    sideDragging,
    onViewportResize,
    resizeSide,
    resetSide,
    commitSide,
  }
}
