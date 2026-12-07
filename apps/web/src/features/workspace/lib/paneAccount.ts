import type { PtyPreset } from '@ccm/shared'
import { AUTO_PICK, SYSTEM_ID, autoTarget, canAuto, type LimitsByHome } from '@features/accounts/lib/accountView'
import type { AccountGroup, AccountProvider } from '@features/accounts/lib/bridge'

export const accountProviderOf = (preset: PtyPreset | undefined): AccountProvider | null => (preset === 'claude' || preset === 'codex' ? preset : null)

export function pickedAccountId(g: AccountGroup): string {
  if (g.pick === AUTO_PICK) return canAuto(g) ? AUTO_PICK : SYSTEM_ID
  return g.list.some((a) => a.id === g.pick) ? g.pick : SYSTEM_ID
}

export function launchAccountId(group: AccountGroup, limits: LimitsByHome, choice: string | null, now = Date.now()): string | undefined {
  const id = choice && (choice === AUTO_PICK || group.list.some((a) => a.id === choice)) ? choice : pickedAccountId(group)
  if (id === AUTO_PICK) return autoTarget(group, limits, now)?.id
  return id === SYSTEM_ID ? undefined : id
}

export const sanitizeAccount = (v: unknown): string | undefined => (typeof v === 'string' && v && v.length <= 64 ? v : undefined)
