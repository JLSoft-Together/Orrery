import { pageVisible, type SettingsEnv, type SettingsPage } from '../components'

export interface PageLock {
  reasonKey: string
  actionKey: string
  target: SettingsPage
}

const LOCKS: Partial<Record<SettingsPage, PageLock>> = {
  remote: { reasonKey: 'v117set.lock.remote.reason', actionKey: 'v117set.lock.openGeneral', target: 'general' },
  devices: { reasonKey: 'v117set.lock.devices.reason', actionKey: 'v117set.lock.openGeneral', target: 'general' },
}

export function pageLock(page: SettingsPage, env: SettingsEnv): PageLock | null {
  if (pageVisible(page, env)) return null
  return LOCKS[page] ?? null
}

export function lockedPages(pages: readonly SettingsPage[], env: SettingsEnv): SettingsPage[] {
  return pages.filter((p) => pageLock(p, env) !== null)
}
