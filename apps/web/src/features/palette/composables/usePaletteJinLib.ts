import { computed, ref, watch, type Component, type ComputedRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { Library } from 'lucide-vue-next'
import { hasJinKit, jinLibIndex, type JinLibModule } from '../../../core/lib/jinKit'
import { useUiStore } from '../../../core/stores/ui'
import { useToastsStore } from '../../../core/stores/toasts'
import { workCwd, useWorkspaceStore } from '../../workspace/stores/workspace'
import { foldText, matchModules, parseLibQuery, showCommand } from '../lib/jinLib'
import type { Searchable } from '../lib/paletteSearch'

export interface PaletteLibItem extends Searchable {
  id: string
  group: 'actions'
  bucket?: undefined
  sub?: string
  icon: Component
  run: () => void
}

export function usePaletteJinLib(query: () => string): ComputedRef<PaletteLibItem[]> {
  const { t } = useI18n()
  const ui = useUiStore()
  const toasts = useToastsStore()
  const workspace = useWorkspaceStore()
  const modules = ref<JinLibModule[]>([])
  let loaded = false

  watch(
    () => hasJinKit && parseLibQuery(query()) !== null,
    async (on) => {
      if (!on || loaded) return
      loaded = true
      modules.value = await jinLibIndex()
    },
    { immediate: true },
  )

  function fill(m: JinLibModule): void {
    const cmd = showCommand(m.id)
    if (!cmd) return
    const active = workspace.activeKey ? workspace.panes.find((p) => p.key === workspace.activeKey) : undefined
    ui.setView('workspace')
    workspace.runScript(active ? workCwd(active) : undefined, cmd, { typeOnly: true })
    toasts.push({ id: 'jin-lib-fill', kind: 'info', text: t('jinKit.lib.filled', { id: m.id }), timeoutMs: 4000 })
  }

  return computed(() => {
    const text = parseLibQuery(query())
    if (text === null || !modules.value.length) return []
    return matchModules(modules.value, text).map((m) => ({
      id: `lib:${m.id}`,
      group: 'actions' as const,
      label: m.id,
      exact: m.id.toLowerCase(),
      hay: foldText(m.id),
      sub: [m.platform, m.summary].filter(Boolean).join(', '),
      icon: Library,
      run: () => fill(m),
    }))
  })
}
