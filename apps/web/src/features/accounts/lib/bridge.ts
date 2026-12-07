import { desktop, type AccountLoginEvent, type AccountProvider, type AccountsList } from '../../../core/lib/desktop'

export type { AccountInfo, AccountGroup, AccountLoginEvent, AccountProvider, AccountsList } from '../../../core/lib/desktop'

export type AccountOp = { ok: true } | { ok: false; error: string }

const b = desktop

export const hasAccounts = typeof b?.accountsList === 'function'

export const accountsList = (): Promise<AccountsList | null> => b?.accountsList?.().catch(() => null) ?? Promise.resolve(null)

export const accountsAdd = (provider: AccountProvider): Promise<{ id: string } | null> => b?.accountsAdd?.(provider).catch(() => null) ?? Promise.resolve(null)

export function toOp(raw: unknown): AccountOp {
  if (raw && typeof raw === 'object') {
    const r = raw as { ok?: unknown; error?: unknown }
    if (typeof r.error === 'string' && r.error) return { ok: false, error: r.error }
    if (r.ok === false) return { ok: false, error: 'failed' }
  }
  return { ok: true }
}

function call(fn: (() => Promise<unknown>) | undefined): Promise<AccountOp> {
  if (!fn) return Promise.resolve({ ok: false, error: 'unavailable' })
  return fn().then(toOp, (e: unknown) => ({ ok: false, error: String((e as { message?: unknown })?.message ?? e).toLowerCase().includes('busy') ? 'busy' : 'failed' }))
}

export const accountsRelogin = (provider: AccountProvider, id: string): Promise<AccountOp> => call(b?.accountsRelogin ? () => b.accountsRelogin!(provider, id) : undefined)

export const accountsCancel = (provider: AccountProvider, id: string): Promise<AccountOp> => call(b?.accountsCancel ? () => b.accountsCancel!(provider, id) : undefined)

export const accountsPick = (provider: AccountProvider, pick: string): Promise<AccountOp> => call(b?.accountsPick ? () => b.accountsPick!(provider, pick) : undefined)

export const accountsRemove = (provider: AccountProvider, id: string, inUse: string[]): Promise<AccountOp> =>
  call(b?.accountsRemove ? () => b.accountsRemove!(provider, id, inUse) : undefined)

export const onAccountsLogin = (handler: (e: AccountLoginEvent) => void): (() => void) => b?.onAccountsLogin?.(handler) ?? (() => {})

export const onAccountsChanged = (handler: () => void): (() => void) => b?.onAccountsChanged?.(handler) ?? (() => {})
