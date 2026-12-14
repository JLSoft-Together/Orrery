import { ipcRenderer } from 'electron'

type Op = { op: 'set'; key: string; value: string } | { op: 'remove'; key: string }
type Revs = Record<string, number>
type Boot = { mode?: string; values?: Record<string, string>; revs?: Revs; tombstones?: Record<string, string> }
type Changed = { keys?: unknown; revs?: Revs; values?: Record<string, string | null> }
type ImportReq = { mode: 'first' | 'newer'; entries: Record<string, string>; removes?: string[]; revs?: Revs }

declare const __ccmShell: { prefs?: Boot }

const PREFIX = 'ccm.'
const REVS_KEY = 'ccm-shell.prefsRevs'
const APPLY = 'ccm:prefs-apply'
const IMPORT = 'ccm:prefs-import'
const CHANGED = 'ccm:prefs-changed'
const HELD = '__ccmPrefsHeld'
const HELD_EVENT = 'ccm-prefs-held'

const isPref = (k: unknown): k is string => typeof k === 'string' && k.startsWith(PREFIX)
const own = (o: object, k: string): boolean => Object.prototype.hasOwnProperty.call(o, k)

type HeldBox = { held: string[]; notice: string[] }

const prefKeys = (v: unknown): string[] => (Array.isArray(v) ? v.filter(isPref) : [])

function reportHeld(ack: unknown): void {
  const a = ack && typeof ack === 'object' ? (ack as { held?: unknown; notice?: unknown }) : null
  if (!a || !Array.isArray(a.held)) return
  const w = window as unknown as Record<string, HeldBox | undefined>
  const box = w[HELD] ?? { held: [], notice: [] }
  const held = prefKeys(a.held)
  const notice = prefKeys(a.notice)
  if (!notice.length && held.join('\n') === box.held.join('\n')) return
  w[HELD] = { held, notice: [...box.notice, ...notice] }
  try {
    window.dispatchEvent(new Event(HELD_EVENT))
  } catch {}
}

export function installPrefs(): void {
  const boot = typeof __ccmShell === 'object' ? __ccmShell.prefs : undefined
  if (!boot || typeof Storage === 'undefined') return
  let store: Storage
  try {
    store = window.localStorage
  } catch {
    return
  }
  const proto = Storage.prototype
  const rawSet = proto.setItem
  const rawRemove = proto.removeItem
  const rawClear = proto.clear
  const revs: Revs = (() => {
    try {
      const v: unknown = JSON.parse(store.getItem(REVS_KEY) ?? '{}')
      return v && typeof v === 'object' && !Array.isArray(v) ? (v as Revs) : {}
    } catch {
      return {}
    }
  })()
  const seq: Revs = {}
  const acked: Revs = {}
  let queue: Op[] = []
  let ready = false
  let scheduled = false
  let revsDirty = false

  const saveRevs = (): void => {
    if (!revsDirty) return
    revsDirty = false
    try {
      rawSet.call(store, REVS_KEY, JSON.stringify(revs))
    } catch {}
  }

  const settle = (ack: unknown, sent: Revs): void => {
    reportHeld(ack)
    const got = ack && typeof ack === 'object' ? (ack as { revs?: Revs }).revs : undefined
    if (!got) return
    for (const [k, rev] of Object.entries(got)) {
      if (typeof rev !== 'number') continue
      const fresh = (seq[k] ?? 0) === (sent[k] ?? 0)
      revs[k] = fresh ? rev : rev + 1
      acked[k] = sent[k] ?? 0
    }
    revsDirty = true
    saveRevs()
  }

  const send = (): void => {
    scheduled = false
    saveRevs()
    if (!ready || !queue.length) return
    const ops = queue
    queue = []
    const sent: Revs = {}
    for (const o of ops) sent[o.key] = seq[o.key] ?? 0
    ipcRenderer.invoke(APPLY, ops).then((ack) => settle(ack, sent), () => undefined)
  }

  const schedule = (): void => {
    if (scheduled) return
    scheduled = true
    queueMicrotask(send)
  }

  const local = (op: Op): void => {
    revs[op.key] = (revs[op.key] ?? 0) + 1
    seq[op.key] = (seq[op.key] ?? 0) + 1
    revsDirty = true
    queue.push(op)
    schedule()
  }

  proto.setItem = function (this: Storage, key: string, value: string): void {
    rawSet.call(this, key, value)
    if (this === store && isPref(key)) local({ op: 'set', key, value: String(value) })
  }
  proto.removeItem = function (this: Storage, key: string): void {
    const had = this === store && isPref(key) && this.getItem(key) !== null
    rawRemove.call(this, key)
    if (had) local({ op: 'remove', key })
  }
  proto.clear = function (this: Storage): void {
    const keys: string[] = []
    if (this === store) for (let i = 0; i < this.length; i++) if (isPref(this.key(i))) keys.push(this.key(i) as string)
    rawClear.call(this)
    for (const key of keys) local({ op: 'remove', key })
  }

  const current = (): Record<string, string> => {
    const out: Record<string, string> = {}
    for (let i = 0; i < store.length; i++) {
      const k = store.key(i)
      if (isPref(k)) out[k] = store.getItem(k) ?? ''
    }
    return out
  }

  let request: ImportReq | null = null
  if (boot.mode === 'serve') {
    const values = boot.values ?? {}
    const tombs = boot.tombstones ?? {}
    const fileRevs = boot.revs ?? {}
    const have = current()
    const sets: Record<string, string> = {}
    const removes: string[] = []
    const pageRevs: Revs = {}
    for (const k of new Set([...Object.keys(values), ...Object.keys(tombs)])) {
      const fileRev = fileRevs[k] ?? 0
      const pageRev = revs[k] ?? 0
      const had = have[k]
      if (pageRev > fileRev) {
        if (had !== undefined) sets[k] = had
        else removes.push(k)
        pageRevs[k] = pageRev
        continue
      }
      const want = own(values, k) ? values[k] : undefined
      if (want !== undefined) {
        if (had !== want) rawSet.call(store, k, want)
      } else if (had !== undefined) rawRemove.call(store, k)
      revs[k] = fileRev
    }
    for (const [k, v] of Object.entries(have)) {
      if (own(values, k) || own(tombs, k)) continue
      sets[k] = v
      pageRevs[k] = Math.max(revs[k] ?? 0, 1)
    }
    revsDirty = true
    saveRevs()
    if (Object.keys(pageRevs).length) request = { mode: 'newer', entries: sets, removes, revs: pageRevs }
  } else request = { mode: 'first', entries: {} }

  const onChanged = (_event: unknown, payload: unknown): void => {
    const p = payload && typeof payload === 'object' ? (payload as Changed) : null
    if (!p || !Array.isArray(p.keys)) return
    for (const k of p.keys) {
      if (!isPref(k) || (seq[k] ?? 0) !== (acked[k] ?? 0) || queue.some((o) => o.key === k)) continue
      const next = p.values?.[k] ?? null
      const old = store.getItem(k)
      if (next === old) continue
      if (next === null) rawRemove.call(store, k)
      else rawSet.call(store, k, next)
      if (typeof p.revs?.[k] === 'number') revs[k] = p.revs[k]
      revsDirty = true
      try {
        window.dispatchEvent(new StorageEvent('storage', { key: k, oldValue: old, newValue: next, storageArea: store, url: location.href }))
      } catch {}
    }
    saveRevs()
  }

  const start = (): void => {
    ipcRenderer.on(CHANGED, onChanged)
    window.addEventListener('pagehide', send)
    const req = request
    if (!req) {
      ready = true
      schedule()
      return
    }
    if (req.mode === 'first') req.entries = current()
    const sent: Revs = { ...seq }
    ipcRenderer
      .invoke(IMPORT, req)
      .then((ack) => settle(ack, sent), () => undefined)
      .finally(() => {
        ready = true
        schedule()
      })
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start, { once: true })
  else start()
}
