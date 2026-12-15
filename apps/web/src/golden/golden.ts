const RAW = Symbol('orrery.golden.raw')
const FN_CALLS = new WeakMap<object, { input: unknown[]; output: unknown }[]>()

export interface GoldenCall {
  input: unknown[]
  output: unknown
  tracked: boolean
}

export interface GoldenRecord {
  testPath: string
  testName: string
  module: string
  fn: string
  calls: GoldenCall[]
  asserted: string[]
  env: { tz: string; now: string; locale: string }
}

const isPlain = (v: unknown): v is Record<string, unknown> | unknown[] => {
  if (typeof v !== 'object' || v === null) return false
  if (Array.isArray(v)) return true
  const proto = Object.getPrototypeOf(v)
  return proto === Object.prototype || proto === null
}

const childPath = (base: string, key: string, parentIsArray: boolean): string => {
  if (parentIsArray && /^\d+$/.test(key)) return `${base}[${key}]`
  return base === '' ? key : `${base}.${key}`
}

export function track<T>(value: T, sink: Set<string>, base = '', keep?: Map<object, unknown>): T {
  if (!isPlain(value) || Object.isFrozen(value)) return value
  const isArr = Array.isArray(value)
  const cache = new Map<string, unknown>()
  return new Proxy(value as object, {
    get(target, key, receiver) {
      if (key === RAW) return target
      if (typeof key === 'symbol') return Reflect.get(target, key, receiver)
      const v = Reflect.get(target, key, target) as unknown
      if (typeof v === 'function' || !Object.hasOwn(target, key)) return v
      const path = childPath(base, key, isArr)
      sink.add(path)
      if (keep?.has(v as object)) return keep.get(v as object)
      if (!isPlain(v)) return v
      let p = cache.get(key)
      if (p === undefined || unwrap(p) !== v) {
        p = track(v, sink, path, keep)
        cache.set(key, p)
      }
      return p
    },
    has(target, key) {
      if (typeof key === 'string' && Object.hasOwn(target, key)) sink.add(childPath(base, key, isArr))
      return Reflect.has(target, key)
    },
    ownKeys(target) {
      sink.add(base)
      return Reflect.ownKeys(target)
    },
  }) as T
}

export function unwrap<T>(v: T): T {
  if (typeof v === 'object' && v !== null) {
    const raw = (v as Record<symbol, unknown>)[RAW]
    if (raw !== undefined) return raw as T
  }
  return v
}

export function deepRaw<T>(v: T, seen = new Set<unknown>()): T {
  const r = unwrap(v)
  if (r !== v) return r
  if (!isPlain(v) || seen.has(v)) return v
  seen.add(v)
  if (Array.isArray(v)) {
    let changed = false
    const out = v.map((x) => {
      const y = deepRaw(x, seen)
      if (y !== x) changed = true
      return y
    })
    return (changed ? out : v) as T
  }
  let changed = false
  const out: Record<string, unknown> = {}
  for (const [k, x] of Object.entries(v)) {
    const y = deepRaw(x, seen)
    if (y !== x) changed = true
    out[k] = y
  }
  return (changed ? out : v) as T
}

export function toJson(v: unknown, seen = new Set<unknown>(), undef = false): unknown {
  v = unwrap(v)
  if (v === undefined) return undefined
  if (v === null || typeof v === 'string' || typeof v === 'boolean') return v
  if (typeof v === 'number') return Number.isFinite(v) ? v : { $num: String(v) }
  if (typeof v === 'bigint') return { $num: v.toString() }
  if (typeof v === 'function') {
    const calls = FN_CALLS.get(v)
    return calls ? { $fn: v.name, calls } : { $fn: v.name }
  }
  if (v instanceof Date) return Number.isNaN(v.getTime()) ? null : v.toISOString()
  if (typeof v !== 'object') return String(v)
  if (seen.has(v)) return { $cycle: true }
  seen.add(v)
  let out: unknown
  if (Array.isArray(v)) out = v.map((x) => toJson(x, seen, undef) ?? null)
  else if (v instanceof Set) out = [...v].map((x) => toJson(x, seen, undef) ?? null).sort((a, b) => JSON.stringify(a).localeCompare(JSON.stringify(b)))
  else if (v instanceof Map) {
    const o: Record<string, unknown> = {}
    for (const [k, x] of [...v.entries()].sort((l, r) => String(l[0]).localeCompare(String(r[0])))) o[String(k)] = toJson(x, seen, undef) ?? null
    out = o
  } else {
    const o: Record<string, unknown> = {}
    for (const k of Object.keys(v).sort()) {
      const x = toJson((v as Record<string, unknown>)[k], seen, undef)
      if (x !== undefined) o[k] = x
      else if (undef) o[k] = { $undef: true }
    }
    out = o
  }
  seen.delete(v)
  return out
}

function recording(fn: (...a: unknown[]) => unknown): (...a: unknown[]) => unknown {
  const calls: { input: unknown[]; output: unknown }[] = []
  const seen = new Set<string>()
  const wrapped = function (this: unknown, ...a: unknown[]) {
    const out = fn.apply(this, a)
    const input = a.map((x) => toJson(x) ?? null)
    const key = JSON.stringify(input)
    if (!seen.has(key)) {
      seen.add(key)
      calls.push({ input, output: toJson(out) ?? null })
    }
    return out
  }
  Object.defineProperty(wrapped, 'name', { value: fn.name })
  FN_CALLS.set(wrapped, calls)
  return wrapped
}

export function recordFns(args: unknown[]): unknown[] {
  return args.map((a) => {
    if (typeof a === 'function') return recording(a as (...x: unknown[]) => unknown)
    if (!isPlain(a) || Array.isArray(a) || !Object.values(a).some((v) => typeof v === 'function')) return a
    return Object.fromEntries(Object.entries(a).map(([k, v]) => [k, typeof v === 'function' ? recording(v as (...x: unknown[]) => unknown) : v]))
  })
}

export function leafPaths(paths: Iterable<string>): string[] {
  const stripped = new Set<string>()
  for (const raw of paths) {
    let p = raw
    for (;;) {
      const next = p.replace(/(\[\d+\]|\.length)$/, '').replace(/^length$/, '')
      if (next === p) break
      p = next
    }
    stripped.add(p)
  }
  const all = [...stripped]
  const out = all.filter((p) => p !== '' && !all.some((q) => q !== p && (q.startsWith(`${p}.`) || q.startsWith(`${p}[`))))
  out.sort()
  if (out.length === 0 && stripped.size > 0) return ['$']
  return out
}

export function slugify(name: string): string {
  const s = name
    .normalize('NFKD')
    .replace(/[̀-ͯ]/g, '')
    .toLowerCase()
    .replace(/đ/g, 'd')
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
  return s.slice(0, 80) || 'case'
}

export function normalizePath(p: string): string {
  return p.replace(/\[\d+\]/g, '[]')
}

export type Captured<T> = { ok: true; value: T } | { ok: false; error: unknown; snapshot: { $throw: string } }

export function captureThrow<T>(run: () => T): Captured<T> {
  try {
    return { ok: true, value: run() }
  } catch (error) {
    const name = error instanceof Error ? error.name : 'Error'
    const message = error instanceof Error ? error.message : String(error)
    return { ok: false, error, snapshot: { $throw: `${name}: ${message}` } }
  }
}
