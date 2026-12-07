import { i18n } from '../../../i18n'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { useToastsStore } from '../../../core/stores/toasts'
import { isTerm, resumeIdOf, useWorkspaceStore, type Pane } from '../../workspace/stores/workspace'
import { SYSTEM_ID, accountOf } from '../lib/accountView'
import type { AccountGroup, AccountInfo, AccountProvider } from '../lib/bridge'
import { pickAccount, type PickLimit } from '../lib/pickAccount'
import { openElsewhere, switchBlock, type BlockReason, type SwitchInput } from '../lib/switchGate'
import { useAccountsStore } from '../stores/accounts'

type AccountPane = Pane

export interface SwitchOptions {
  prefill?: string
  onReady?: () => void
}

const t = (key: string, named?: Record<string, unknown>): string => i18n.global.t(key, named ?? {})

export const paneProvider = (p: Pane | undefined): AccountProvider | null => (p && isTerm(p) && (p.preset === 'claude' || p.preset === 'codex') ? p.preset : null)

export const paneAccountId = (p: Pane, group: AccountGroup): string => {
  const id = (p as AccountPane).account
  return id && accountOf(group, id) ? id : SYSTEM_ID
}

export const blockText = (reason: BlockReason): string => t(`accounts.pane.block.${reason}`)

export function useSwitchAccount() {
  const workspace = useWorkspaceStore()
  const terminals = useTerminalsStore()
  const accounts = useAccountsStore()
  const toasts = useToastsStore()

  const paneOf = (key: string): Pane | undefined => workspace.panes.find((p) => p.key === key)
  const termOf = (p: Pane) => {
    const term = p.terminalId ? terminals.byId[p.terminalId] : undefined
    return term && term.status !== 'stale' ? term : undefined
  }

  function inputFor(pane: Pane, accountId: string): SwitchInput {
    const provider = paneProvider(pane)
    const group = provider ? accounts.groups[provider] : null
    const term = termOf(pane)
    const sessionId = resumeIdOf(pane)
    return {
      provider,
      paneState: pane.state,
      sessionId,
      status: term?.status,
      limitHit: !!term?.limitHit,
      elsewhere: sessionId ? openElsewhere(sessionId, pane.terminalId, terminals.live) : false,
      currentId: group ? paneAccountId(pane, group) : SYSTEM_ID,
      target: group ? accountOf(group, accountId) : null,
    }
  }

  const blockFor = (pane: Pane, accountId: string): BlockReason | null => switchBlock(inputFor(pane, accountId))

  function hitsFor(provider: AccountProvider): Record<string, number | null> {
    const group = accounts.groups[provider]
    const out: Record<string, number | null> = {}
    for (const p of workspace.panes) {
      const hit = paneProvider(p) === provider ? termOf(p)?.limitHit : undefined
      if (!hit) continue
      const at = hit.resetsAt ? Date.parse(hit.resetsAt) : NaN
      out[paneAccountId(p, group)] = Number.isFinite(at) ? at : null
    }
    return out
  }

  function targetFor(pane: Pane): AccountInfo | null {
    const provider = paneProvider(pane)
    if (!provider) return null
    const group = accounts.groups[provider]
    const limits = accounts.limitsByHome[provider] as Record<string, PickLimit>
    return pickAccount({ group, limits, currentId: paneAccountId(pane, group), hits: hitsFor(provider) })
  }

  function switchPane(paneKey: string, accountId: string, opts: SwitchOptions = {}): boolean {
    const pane = paneOf(paneKey)
    if (!pane) return false
    const input = inputFor(pane, accountId)
    const reason = switchBlock(input)
    if (reason === 'same') return false
    if (reason || !input.target) {
      toasts.push({ kind: 'warning', text: blockText(reason ?? 'login') })
      return false
    }
    opts.onReady?.()
    const patch: Partial<AccountPane> = { account: input.target.id }
    if (opts.prefill) patch.prefill = opts.prefill
    if (input.provider === 'codex') patch.resume = input.sessionId
    workspace.update(paneKey, patch as Partial<Pane>)
    workspace.requestRestart(paneKey)
    toasts.push({ kind: 'info', text: t('accounts.pane.switched', { email: input.target.email ?? t('accounts.footer.noEmail') }) })
    return true
  }

  function continueWith(paneKey: string, accountId: string, opts: { text?: string; onReady?: () => void } = {}): boolean {
    const text = opts.text?.trim()
    return switchPane(paneKey, accountId, { prefill: text || undefined, onReady: opts.onReady })
  }

  function next(paneKey: string): boolean {
    const pane = paneOf(paneKey)
    if (!pane || !paneProvider(pane)) {
      toasts.push({ kind: 'warning', text: blockText('provider') })
      return false
    }
    const target = targetFor(pane)
    if (!target) {
      toasts.push({ kind: 'warning', text: t('accounts.pane.noneLeft') })
      return false
    }
    return switchPane(paneKey, target.id)
  }

  return { paneOf, blockFor, targetFor, switchPane, continueWith, next }
}
