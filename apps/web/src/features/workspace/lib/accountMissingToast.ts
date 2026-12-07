import { i18n } from '../../../i18n'
import { useToastsStore } from '../../../core/stores/toasts'

const shown = new Set<string>()

export function notifyAccountMissing(sessionId: string, accountId: string | undefined): void {
  if (shown.has(sessionId)) return
  shown.add(sessionId)
  useToastsStore().push({
    id: `account-missing-${sessionId}`,
    kind: 'warning',
    text: i18n.global.t('accountMissingV117.toast', { id: accountId ?? '' }),
  })
}
