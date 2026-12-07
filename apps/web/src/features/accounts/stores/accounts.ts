import { computed, ref } from 'vue'
import { defineStore } from 'pinia'
import { i18n } from '../../../i18n'
import { useToastsStore } from '../../../core/stores/toasts'
import { AUTO_PICK, PROVIDERS, accountOf, autoTarget, emptyGroup, nearLimit, normalizeGroup, selectedId, showSwitcher, type LimitsByHome } from '../lib/accountView'
import * as api from '../lib/bridge'
import type { AccountGroup, AccountLoginEvent, AccountProvider } from '../lib/bridge'

export type LoginState = 'waiting' | 'failed'

export interface PendingLogin {
  id: string
  state: LoginState
  reason: string | null
  relogin: boolean
}

type Pending = Record<AccountProvider, PendingLogin | null>
type PaneCounts = Record<AccountProvider, Record<string, number>>

const t = (key: string, named?: Record<string, unknown>, plural?: number): string =>
  plural === undefined ? i18n.global.t(key, named ?? {}) : i18n.global.t(key, named ?? {}, plural)

export const useAccountsStore = defineStore('accounts', () => {
  const groups = ref<Record<AccountProvider, AccountGroup>>({ claude: emptyGroup(), codex: emptyGroup() })
  const loaded = ref(false)
  const loading = ref(false)
  const loadFailed = ref(false)
  const pending = ref<Pending>({ claude: null, codex: null })
  const paneCountByAccount = ref<PaneCounts>({ claude: {}, codex: {} })
  const limitsByHome = ref<Record<AccountProvider, LimitsByHome>>({ claude: {}, codex: {} })
  const loginPaneRequest = ref<{ provider: AccountProvider; seq: number } | null>(null)
  const cancelled = new Set<AccountProvider>()
  let unsubscribe: Array<() => void> = []
  let seq = 0

  const switcher = computed(() => ({ claude: showSwitcher(groups.value.claude), codex: showSwitcher(groups.value.codex) }))
  const anySwitcher = computed(() => switcher.value.claude || switcher.value.codex)

  const seenAuto = ref<Record<AccountProvider, string | null>>({ claude: null, codex: null })
  const autoTargetId = (p: AccountProvider): string | null =>
    selectedId(groups.value[p]) === AUTO_PICK ? (autoTarget(groups.value[p], limitsByHome.value[p])?.id ?? null) : null
  const autoChanged = (p: AccountProvider): boolean => {
    const id = autoTargetId(p)
    return !!id && !!seenAuto.value[p] && id !== seenAuto.value[p]
  }
  const attention = computed(() =>
    PROVIDERS.some((p) => switcher.value[p] && (autoChanged(p) || nearLimit(groups.value[p], limitsByHome.value[p]))),
  )

  function observeAuto(): void {
    for (const p of PROVIDERS) {
      const id = autoTargetId(p)
      if (id && !seenAuto.value[p]) seenAuto.value = { ...seenAuto.value, [p]: id }
    }
  }

  function ackAuto(p: AccountProvider): void {
    const id = autoTargetId(p)
    if (id) seenAuto.value = { ...seenAuto.value, [p]: id }
  }

  const emailOf =(provider: AccountProvider, id: string): string => accountOf(groups.value[provider], id)?.email ?? t('accounts.footer.noEmail')
  const panesOf = (provider: AccountProvider, id: string): number => paneCountByAccount.value[provider][id] ?? 0

  async function load(): Promise<void> {
    loading.value = true
    const raw = await api.accountsList()
    if (raw) groups.value = { claude: normalizeGroup(raw.claude), codex: normalizeGroup(raw.codex) }
    loadFailed.value = !raw && api.hasAccounts
    loaded.value = true
    loading.value = false
    observeAuto()
  }

  function setPaneCounts(provider: AccountProvider, counts: Record<string, number>): void {
    paneCountByAccount.value = { ...paneCountByAccount.value, [provider]: { ...counts } }
  }

  function setLimits(provider: AccountProvider, limits: LimitsByHome): void {
    limitsByHome.value = { ...limitsByHome.value, [provider]: { ...limits } }
    observeAuto()
  }

  function setPending(provider: AccountProvider, value: PendingLogin | null): void {
    pending.value = { ...pending.value, [provider]: value }
  }

  async function pick(provider: AccountProvider, id: string): Promise<void> {
    const g = groups.value[provider]
    if (id === AUTO_PICK ? g.list.filter((a) => a.loggedIn).length < 2 : !accountOf(g, id)) return
    if (g.pick === id) return
    const before = g.pick
    groups.value = { ...groups.value, [provider]: { ...g, pick: id } }
    const r = await api.accountsPick(provider, id)
    if (!r.ok) groups.value = { ...groups.value, [provider]: { ...groups.value[provider], pick: before } }
  }

  const isWaiting = (provider: AccountProvider): boolean => pending.value[provider]?.state === 'waiting'

  async function start(provider: AccountProvider, relogin: boolean, id: string): Promise<void> {
    if (isWaiting(provider)) return
    cancelled.delete(provider)
    setPending(provider, { id, state: 'waiting', reason: null, relogin })
    if (relogin) {
      const r = await api.accountsRelogin(provider, id)
      if (!r.ok && isWaiting(provider)) setPending(provider, { id, state: 'failed', reason: r.error, relogin })
      return
    }
    const res = await api.accountsAdd(provider)
    const cur = pending.value[provider]
    if (!cur) {
      if (cancelled.delete(provider) && res?.id) void api.accountsCancel(provider, res.id)
      return
    }
    if (!res) {
      if (cur.state === 'waiting') setPending(provider, { id: '', state: 'failed', reason: 'unavailable', relogin })
      return
    }
    if (cur.state === 'waiting') setPending(provider, { ...cur, id: res.id })
  }

  const add = (provider: AccountProvider): Promise<void> => start(provider, false, '')
  const relogin = (provider: AccountProvider, id: string): Promise<void> => start(provider, true, id)

  async function cancel(provider: AccountProvider): Promise<void> {
    const cur = pending.value[provider]
    setPending(provider, null)
    if (!cur) return
    if (cur.state === 'waiting' && !cur.id) cancelled.add(provider)
    if (cur.state === 'waiting' && cur.id) await api.accountsCancel(provider, cur.id)
  }

  const dismiss = (provider: AccountProvider): void => setPending(provider, null)

  function openLoginPane(provider: AccountProvider): void {
    loginPaneRequest.value = { provider, seq: ++seq }
  }

  async function remove(provider: AccountProvider, id: string, inUse: string[] = []): Promise<boolean> {
    const email = emailOf(provider, id)
    const toasts = useToastsStore()
    const r = await api.accountsRemove(provider, id, inUse)
    if (r.ok) {
      toasts.push({ kind: 'info', text: t('accounts.removed', { email }) })
      await load()
      return true
    }
    const text = r.error === 'busy' ? t('accounts.removeBusy', { email, n: inUse.length || panesOf(provider, id) }, inUse.length || panesOf(provider, id)) : t('accounts.removeFailed', { email })
    toasts.push({ kind: 'warning', text })
    return false
  }

  function onLogin(e: AccountLoginEvent): void {
    if (!PROVIDERS.includes(e.provider)) return
    const cur = pending.value[e.provider]
    if (cur && cur.id && e.id && cur.id !== e.id) return
    if (!cur && (e.state === 'waiting' || e.state === 'failed')) return
    const toasts = useToastsStore()
    if (e.state === 'waiting') {
      if (cur && cur.state === 'waiting' && !cur.id && e.id) setPending(e.provider, { ...cur, id: e.id })
      return
    }
    if (e.state === 'failed') {
      setPending(e.provider, { id: e.id || cur?.id || '', state: 'failed', reason: e.reason ?? null, relogin: cur?.relogin ?? false })
      return
    }
    setPending(e.provider, null)
    if (e.state === 'duplicate') {
      const email = e.reason && e.reason.includes('@') ? e.reason : null
      toasts.push({ kind: 'info', text: email ? t('accounts.duplicate', { email }) : t('accounts.duplicateGeneric') })
    }
    if (e.state === 'done') {
      void load().then(() => toasts.push({ kind: 'info', text: t('accounts.signedIn', { email: emailOf(e.provider, e.id) }) }))
    }
  }

  function startWatching(): void {
    if (unsubscribe.length) return
    unsubscribe = [api.onAccountsLogin(onLogin), api.onAccountsChanged(() => void load())]
    void load()
  }

  function stopWatching(): void {
    for (const off of unsubscribe) off()
    unsubscribe = []
  }

  return {
    groups,
    loaded,
    loading,
    loadFailed,
    pending,
    paneCountByAccount,
    limitsByHome,
    loginPaneRequest,
    switcher,
    anySwitcher,
    attention,
    autoChanged,
    observeAuto,
    ackAuto,
    load,
    pick,
    add,
    relogin,
    cancel,
    dismiss,
    remove,
    openLoginPane,
    setPaneCounts,
    setLimits,
    startWatching,
    stopWatching,
    onLogin,
  }
})
