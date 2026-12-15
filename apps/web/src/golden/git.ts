import * as shared from '@ccm/shared'
import { FAVORITES_KEY, REFS_VIEW_KEY, readFavorites, readRefsView, writeFavorites, writeRefsView } from '../features/git/lib/refPrefs'
import { readMethod, writeMethod } from '../features/git/lib/prView'
import type { RefsOk } from '../features/git/lib/gitRefs'

const put = (key: string, raw: string | null): void => {
  if (raw === null) localStorage.removeItem(key)
  else localStorage.setItem(key, raw)
}

const memory = (raw: string | null) => {
  const m = new Map<string, string>()
  if (raw !== null) m.set('ccm.gh.mergeMethod', raw)
  return { getItem: (k: string) => m.get(k) ?? null, setItem: (k: string, v: string) => void m.set(k, v) }
}

export const checkBranchName = (name: unknown) => shared.checkBranchName(name)
export const pushArgs = (local: string, remote: string, branch: string, setUpstream: boolean) => shared.pushArgs(local, remote, branch, setUpstream)

export function readFavoritesFrom(raw: string | null, repo: string, local: RefsOk['local']): string[] {
  put(FAVORITES_KEY, raw)
  return [...readFavorites(repo, { local })].sort()
}

export function writeFavoritesTo(raw: string | null, repo: string, favs: string[]): string | null {
  put(FAVORITES_KEY, raw)
  writeFavorites(repo, new Set(favs))
  return localStorage.getItem(FAVORITES_KEY)
}

export function readRefsViewFrom(raw: string | null): { group: boolean; tags: boolean } {
  put(REFS_VIEW_KEY, raw)
  return readRefsView()
}

export function writeRefsViewTo(v: { group: boolean; tags: boolean }): string | null {
  writeRefsView(v)
  return localStorage.getItem(REFS_VIEW_KEY)
}

export const readMethodFrom = (raw: string | null, root: string) => readMethod(root, memory(raw))

export function writeMethodTo(raw: string | null, root: string, method: shared.GhMergeMethod): string | null {
  const s = memory(raw)
  writeMethod(root, method, s)
  return s.getItem('ccm.gh.mergeMethod')
}
