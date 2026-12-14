import { flashSettingRow } from '../lib/settingsFlash'
import { useUiStore } from '../../../core/stores/ui'
import type { SettingsPage } from '../components'

export function useOpenSetting(): (page: SettingsPage, id: string) => void {
  const ui = useUiStore()
  return (page, id) => {
    ui.settingsPage = page
    ui.settingsOpen = true
    flashSettingRow(id)
  }
}
