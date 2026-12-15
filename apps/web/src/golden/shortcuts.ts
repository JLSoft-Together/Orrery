import {
  availableCommands,
  commandOf,
  defaultKeys,
  effectiveKeys,
  findConflict,
  isOverridden,
  isRebound,
  overrideAction,
  overridePalette,
  overrides,
  reloadOverrides,
  resetAllBindings,
  resetBinding,
  setBinding,
  validateBinding,
} from '../features/shortcuts/bindings'
import { GLOBAL_DEFAULTS } from '../features/shortcuts/defaults'
import type { KeyLike } from '../features/shortcuts/keys'
import { SHORTCUTS, viewShortcuts, workspaceShortcuts } from '../features/shortcuts/lib/shortcuts'

const STORE_KEY = 'ccm.shortcuts'

export interface BindStep {
  op: string
  id?: string
  keys?: string[]
  mac?: boolean
  action?: { t: string; dir?: string }
  e?: KeyLike
}

function step(s: BindStep): unknown {
  const mac = s.mac === true
  const id = s.id ?? ''
  const keys = s.keys ?? []
  switch (s.op) {
    case 'set':
      return setBinding(id, keys, mac)
    case 'validate':
      return validateBinding(id, keys, mac)
    case 'conflict':
      return findConflict(id, keys, mac)
    case 'reset':
      resetBinding(id)
      return null
    case 'resetAll':
      resetAllBindings()
      return null
    case 'effective':
      return effectiveKeys(id, mac)
    case 'defaults':
      return defaultKeys(id, mac)
    case 'overridden':
      return isOverridden(id)
    case 'available':
      return availableCommands(mac)
    case 'commandOf':
      return commandOf(s.action ?? { t: '' })
    case 'rebound':
      return isRebound(s.action ?? { t: '' }, mac)
    case 'action':
      return overrideAction(s.e!, mac)
    case 'palette':
      return overridePalette(s.e!, mac)
    case 'workspace':
      return workspaceShortcuts(mac)
    default:
      return null
  }
}

export function bindingsScenario(stored: string | null, steps: BindStep[]): { out: unknown[]; stored: string | null; ids: string[] } {
  if (stored === null) localStorage.removeItem(STORE_KEY)
  else localStorage.setItem(STORE_KEY, stored)
  reloadOverrides()
  const out = steps.map((s) => step(s))
  return { out, stored: localStorage.getItem(STORE_KEY), ids: Object.keys(overrides.value) }
}

export function shortcutTables(mac: boolean): { app: unknown; view: unknown; globals: unknown } {
  return { app: SHORTCUTS, view: viewShortcuts(mac), globals: GLOBAL_DEFAULTS }
}
