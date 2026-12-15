import { NOTIFY_ROWS, SETTINGS_PAGES, entries, loadPage, nextEntries, takeLegacyReminders } from '../features/settings/components'
import { createUiErrorGate, writeSeen } from '../features/settings/lib/bugReport'
import { clearErrorLog, errorLogCount, errorLogText, recordError, type ErrorKind } from '../features/settings/lib/errorLog'
import { canOfferWhatsNew, type WhatsNewGate } from '../features/settings/lib/onboardingGate'
import { TOURS, tourFor } from '../features/settings/lib/tour'

const PAGE_KEY = 'ccm.settings.page'

export function pageFrom(raw: string | null): { load: string; took: boolean; stored: string | null } {
  if (raw === null) localStorage.removeItem(PAGE_KEY)
  else localStorage.setItem(PAGE_KEY, raw)
  const load = loadPage()
  const took = takeLegacyReminders()
  return { load, took, stored: localStorage.getItem(PAGE_KEY) }
}

export interface LogStep {
  op: 'record' | 'clear' | 'count' | 'text'
  kind?: ErrorKind
  message?: string
  stack?: string[]
  repeat?: number
}

export function errorLogScenario(steps: LogStep[]): unknown[] {
  clearErrorLog()
  const out: unknown[] = []
  for (const s of steps) {
    if (s.op === 'record') {
      for (let i = 0; i < (s.repeat ?? 1); i++) recordError(s.kind ?? 'error', s.repeat ? `${s.message ?? ''} ${i}` : (s.message ?? ''), s.stack ?? [])
      out.push(null)
    } else if (s.op === 'clear') {
      clearErrorLog()
      out.push(null)
    } else if (s.op === 'count') out.push(errorLogCount())
    else out.push(errorLogText())
  }
  clearErrorLog()
  return out
}

export function uiGateScenario(start: number, grace: number | null, calls: { now: number; message: string }[]): boolean[] {
  let t = start
  const gate = grace === null ? createUiErrorGate(() => t) : createUiErrorGate(() => t, grace)
  return calls.map((c) => {
    t = c.now
    return gate(c.message)
  })
}

export function writeSeenTo(seen: string[]): string | null {
  let saved: string | null = null
  writeSeen({ setItem: (_k: string, v: string) => void (saved = v) }, new Set(seen))
  return saved
}

export function registryTables(mac: boolean): unknown {
  return { entries: entries(mac), next: nextEntries(mac), pages: [...SETTINGS_PAGES], notifyRows: NOTIFY_ROWS }
}

export function tourInfo(view: string, terminals: boolean, gate: WhatsNewGate): unknown {
  return { tours: TOURS, tourFor: tourFor(view, terminals), offer: canOfferWhatsNew(gate) }
}
