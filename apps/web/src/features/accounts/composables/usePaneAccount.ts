import { computed, type ComputedRef } from 'vue'
import { Check } from 'lucide-vue-next'
import { i18n } from '../../../i18n'
import type { MenuEntry } from '../../../core/lib/menu'
import type { Pane } from '../../workspace/stores/workspace'
import { limitPct, showSwitcher } from '../lib/accountView'
import type { AccountInfo } from '../lib/bridge'
import { blockText, paneAccountId, paneProvider, useSwitchAccount } from './useSwitchAccount'
import { useAccountsStore } from '../stores/accounts'

export const ACCOUNT_MENU_PREFIX = 'acct:'
const HEAD_ID = `${ACCOUNT_MENU_PREFIX}head`

const t = (key: string, named?: Record<string, unknown>): string => i18n.global.t(key, named ?? {})

export function usePaneAccount(getPane: () => Pane | undefined) {
  const accounts = useAccountsStore()
  const sw = useSwitchAccount()

  const provider = computed(() => paneProvider(getPane()))
  const group = computed(() => (provider.value ? accounts.groups[provider.value] : null))
  const choices = computed(() => !!group.value && showSwitcher(group.value) && getPane()?.state === 'running')
  const current = computed(() => {
    const p = getPane()
    return p && group.value ? paneAccountId(p, group.value) : null
  })
  const target = computed<AccountInfo | null>(() => {
    const p = getPane()
    return p && choices.value ? sw.targetFor(p) : null
  })

  function rowHint(a: AccountInfo, reason: ReturnType<typeof sw.blockFor>): string | undefined {
    if (a.id === current.value) return t('accounts.pane.current')
    if (reason) return blockText(reason)
    const l = provider.value ? accounts.limitsByHome[provider.value][a.homeKey] : undefined
    return l ? t('accounts.limit', { pct: limitPct(l) }) : undefined
  }

  const entries: ComputedRef<MenuEntry[]> = computed(() => {
    const pane = getPane()
    const g = group.value
    if (!pane || !g || !choices.value) return []
    const rows: MenuEntry[] = g.list.map((a) => {
      const reason = sw.blockFor(pane, a.id)
      return {
        id: `${ACCOUNT_MENU_PREFIX}${a.id}`,
        label: a.email ?? t('accounts.footer.noEmail'),
        icon: a.id === current.value ? Check : undefined,
        hint: rowHint(a, reason),
        disabled: reason !== null,
      }
    })
    return [{ separator: true }, { id: HEAD_ID, label: t('accounts.pane.menuHead'), disabled: true }, ...rows]
  })

  function pick(id: string): boolean {
    if (!id.startsWith(ACCOUNT_MENU_PREFIX)) return false
    const pane = getPane()
    if (pane && id !== HEAD_ID) sw.switchPane(pane.key, id.slice(ACCOUNT_MENU_PREFIX.length))
    return true
  }

  function continueWith(id: string, opts: { text?: string; onReady?: () => void } = {}): boolean {
    const pane = getPane()
    return pane ? sw.continueWith(pane.key, id, opts) : false
  }

  return { provider, choices, current, target, entries, pick, continueWith }
}
