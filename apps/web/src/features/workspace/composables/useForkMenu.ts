import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { GitFork } from 'lucide-vue-next'
import type { PtyPreset } from '@ccm/shared'
import type { MenuEntry } from '../../../core/lib/menu'
import { hasDeepSeek, hasTerminals, presetEnabled } from '../../../core/lib/desktop'
import { useUiStore } from '../../../core/stores/ui'
import { canFork } from '../lib/forkSession'
import { useWorkspaceStore } from '../stores/workspace'

export interface ForkTarget {
  preset: PtyPreset
  cwd?: string
  sessionId?: string
  title?: string
}

export function forkReady(x: ForkTarget): boolean {
  return hasTerminals && !!x.cwd && canFork(x.preset, x.sessionId) && presetEnabled(x.preset, hasDeepSeek)
}

export function useForkMenu() {
  const { t } = useI18n()
  const ui = useUiStore()
  const workspace = useWorkspaceStore()
  const state = ref<{ at: DOMRect; trigger: HTMLElement | null; target: ForkTarget } | null>(null)

  const entries = (): MenuEntry[] => {
    const target = state.value?.target
    const ok = !!target && forkReady(target)
    return [{ id: 'fork', label: t('forkV117.menu'), icon: GitFork, disabled: !ok, hint: ok ? undefined : t('forkV117.unavailable') }]
  }

  function open(e: MouseEvent, target: ForkTarget): void {
    e.preventDefault()
    const el = e.currentTarget as HTMLElement
    state.value = { at: e.clientX ? new DOMRect(e.clientX, e.clientY, 0, 0) : el.getBoundingClientRect(), trigger: (document.activeElement as HTMLElement | null) ?? el, target }
  }

  function pick(id: string): void {
    const target = state.value?.target
    if (id !== 'fork' || !target || !forkReady(target)) return
    if (workspace.forkSession(target.preset, target.cwd!, target.sessionId!, target.title)) ui.setView('workspace')
  }

  return { state, entries, open, pick, close: () => (state.value = null) }
}
