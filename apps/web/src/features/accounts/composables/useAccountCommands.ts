import { computed } from 'vue'
import { ArrowRightLeft, UserRound } from 'lucide-vue-next'
import { i18n } from '../../../i18n'
import { useWorkspaceStore } from '../../workspace/stores/workspace'
import { signedIn, showSwitcher, PROVIDERS, selectedId } from '../lib/accountView'
import { useAccountsStore } from '../stores/accounts'
import { paneAccountId, paneProvider, useSwitchAccount } from './useSwitchAccount'

const t = (key: string, named?: Record<string, unknown>): string => i18n.global.t(key, named ?? {})

export function useAccountCommands() {
  const accounts = useAccountsStore()
  const workspace = useWorkspaceStore()
  const sw = useSwitchAccount()

  return computed(() => {
    const pick = PROVIDERS.flatMap((provider) => {
      const g = accounts.groups[provider]
      if (!showSwitcher(g)) return []
      const active = selectedId(g)
      return signedIn(g)
        .filter((a) => a.id !== active)
        .map((a) => {
          const label = t('accounts.pane.palettePick', { provider: t(`accounts.group.${provider}`), email: a.email ?? t('accounts.footer.noEmail') })
          return { id: `c:accountPick:${provider}:${a.id}`, group: 'actions' as const, label, icon: UserRound, run: () => void accounts.pick(provider, a.id) }
        })
    })
    const pane = workspace.panes.find((p) => p.key === workspace.activeKey)
    const provider = paneProvider(pane)
    const g = provider ? accounts.groups[provider] : null
    if (!pane || !g || !showSwitcher(g)) return pick
    const own = paneAccountId(pane, g)
    const key = pane.key
    const cont = signedIn(g)
      .filter((a) => a.id !== own)
      .map((a) => ({
        id: `c:accountContinue:${a.id}`,
        group: 'actions' as const,
        label: t('accounts.pane.paletteContinue', { email: a.email ?? t('accounts.footer.noEmail') }),
        icon: ArrowRightLeft,
        run: () => void sw.switchPane(key, a.id),
      }))
    return [...pick, ...cont]
  })
}
