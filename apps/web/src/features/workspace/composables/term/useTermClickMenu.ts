import { onBeforeUnmount, watch, type ComputedRef, type Ref } from 'vue'
import type { PtyPreset } from '@ccm/shared'
import { useSettingsStore } from '../../../../core/stores/settings'
import { HIDDEN_MENU_THROTTLE_MS, MENU_THROTTLE_MS, useTermMenu } from '../../../click-menu/composables/useTermMenu'
import { useMenuQueueStore } from '../../../click-menu/stores/menuQueue'
import { useTermMenuMouse } from '../../../click-menu/composables/useTermMenuMouse'
import type { TermHandles, TermPaneProps } from './types'

export function useTermClickMenu(props: TermPaneProps, h: TermHandles, host: Ref<HTMLElement | null>, preset: ComputedRef<PtyPreset>) {
  const settings = useSettingsStore()
  const termMenu = useTermMenu({
    term: () => h.term,
    enabled: () => settings.clickMenu && props.visible && props.pane.state === 'running' && (preset.value === 'claude' || preset.value === 'codex'),
    send: (keys) => {
      if (h.conn?.isOpen) h.conn.write(keys)
    },
    focus: () => h.term?.focus(),
    observe: () => props.pane.state === 'running' && (preset.value === 'claude' || preset.value === 'codex'),
    throttle: () => (props.visible ? MENU_THROTTLE_MS : HIDDEN_MENU_THROTTLE_MS),
    blocked: () => !!props.pane.typeKeys,
  })
  const menuQueue = useMenuQueueStore()
  const unregisterMenu = menuQueue.register(props.pane.key, termMenu.pick)
  watch(
    () => termMenu.seen.value,
    (seen) => menuQueue.report(props.pane.key, seen),
    { immediate: true },
  )
  watch(
    () => [settings.clickMenu, props.visible, props.pane.state, preset.value] as const,
    () => termMenu.refresh(),
  )
  const menuMouse = useTermMenuMouse({
    host: () => host.value ?? null,
    term: () => h.term,
    menu: () => termMenu.menu.value,
    click: termMenu.click,
  })
  watch(() => termMenu.menu.value, menuMouse.sync)
  onBeforeUnmount(() => {
    menuMouse.dispose()
    termMenu.dispose()
    unregisterMenu()
  })
  return { termMenu, menuMouse }
}
