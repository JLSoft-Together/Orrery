export const ADVANCED_KEY = 'ccm.settings.advanced.v1'

export type AdvancedMap = Record<string, boolean>
type Store = Pick<Storage, 'getItem' | 'setItem'>

export function parseAdvanced(raw: string | null): AdvancedMap {
  if (!raw) return {}
  try {
    const v: unknown = JSON.parse(raw)
    if (!v || typeof v !== 'object' || Array.isArray(v)) return {}
    const out: AdvancedMap = {}
    for (const [k, on] of Object.entries(v)) if (typeof on === 'boolean') out[k] = on
    return out
  } catch {
    return {}
  }
}

const storage = (): Store | null => {
  try {
    return typeof localStorage === 'undefined' ? null : localStorage
  } catch {
    return null
  }
}

export function readAdvanced(page: string, store: Store | null = storage()): boolean {
  if (!store) return false
  try {
    return parseAdvanced(store.getItem(ADVANCED_KEY))[page] === true
  } catch {
    return false
  }
}

export function writeAdvanced(page: string, open: boolean, store: Store | null = storage()): void {
  if (!store) return
  try {
    const map = parseAdvanced(store.getItem(ADVANCED_KEY))
    if (open) map[page] = true
    else delete map[page]
    store.setItem(ADVANCED_KEY, JSON.stringify(map))
  } catch {
    return
  }
}
