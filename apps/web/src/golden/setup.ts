import { afterAll, afterEach, beforeEach, expect, vi } from 'vitest'
import { mkdirSync, writeFileSync } from 'node:fs'
import { join, relative } from 'node:path'
import { createHash } from 'node:crypto'
import { captureThrow, deepRaw, leafPaths, recordFns, toJson, track, type GoldenRecord } from './golden'
import { GOLDEN_TARGETS } from './targets'

const FIXED_NOW = '2026-12-09T10:00:00.000Z'
const root = process.cwd()

interface Pending {
  module: string
  fn: string
  calls: { input: unknown[]; output: unknown; tracked: boolean }[]
  touched: Set<string>
  primitive: boolean
  env: ReturnType<typeof env>
}

const results: GoldenRecord[] = []
let pending = new Map<string, Pending>()

const env = () => ({
  tz: Intl.DateTimeFormat().resolvedOptions().timeZone,
  now: new Date().toISOString(),
  locale: Intl.DateTimeFormat().resolvedOptions().locale,
})

function inputObjects(plain: unknown[], passed: unknown[]): Map<object, unknown> {
  const out = new Map<object, unknown>()
  plain.forEach((v, i) => {
    if (typeof v === 'object' && v !== null && !out.has(v)) out.set(v, passed[i])
  })
  return out
}

const testPathOf = (): string => relative(root, expect.getState().testPath ?? '')

async function install(): Promise<void> {
  const testPath = testPathOf()
  for (const target of GOLDEN_TARGETS) {
    if (!target.tests.includes(testPath)) continue
    const ns = (await target.load()) as Record<string, unknown>
    for (const fn of target.fns) {
      const current = ns[fn]
      if (typeof current !== 'function' || vi.isMockFunction(current)) continue
      const original = current as (...a: unknown[]) => unknown
      const spy = vi.spyOn(ns as Record<string, never>, fn as never) as unknown as { mockImplementation: (f: never) => void }
      spy.mockImplementation(function (this: unknown, ...args: unknown[]) {
        const name = expect.getState().currentTestName
        if (!name) return original.apply(this, deepRaw(args))
        const plain = deepRaw(args)
        const raw = recordFns(plain)
        const input = raw.map((a) => toJson(a, undefined, target.keepUndefined === true))
        const keep = inputObjects(plain, args)
        const res = captureThrow(() => original.apply(this, raw))
        const key = `${target.module}::${fn}`
        let p = pending.get(key)
        if (!p) {
          p = { module: target.module, fn, calls: [], touched: new Set(), primitive: false, env: env() }
          pending.set(key, p)
        }
        const rec = p
        if (!res.ok) {
          rec.primitive = true
          rec.calls.push({ input: input as unknown[], output: res.snapshot, tracked: false })
          throw res.error
        }
        const finish = (out: unknown): unknown => {
          const isObj = typeof out === 'object' && out !== null && !keep.has(out)
          const snapshot = toJson(out)
          if (!isObj) rec.primitive = true
          rec.calls.push({ input: input as unknown[], output: snapshot, tracked: isObj })
          if (keep.has(out as object)) return keep.get(out as object)
          return isObj ? track(out, rec.touched, '', keep) : out
        }
        if (res.value instanceof Promise)
          return res.value.then(finish, (error: unknown) => {
            rec.primitive = true
            const name = error instanceof Error ? error.name : 'Error'
            const message = error instanceof Error ? error.message : String(error)
            rec.calls.push({ input: input as unknown[], output: { $throw: `${name}: ${message}` }, tracked: false })
            throw error
          })
        return finish(res.value)
      } as never)
    }
  }
}

let uuidSeq = 0
const fixedUuid = (): `${string}-${string}-${string}-${string}-${string}` =>
  `00000000-0000-4000-8000-${(uuidSeq++).toString(16).padStart(12, '0')}`

beforeEach(async () => {
  pending = new Map()
  uuidSeq = 0
  if (!vi.isMockFunction(globalThis.crypto.randomUUID)) vi.spyOn(globalThis.crypto, 'randomUUID').mockImplementation(fixedUuid)
  if (!vi.isFakeTimers()) vi.useFakeTimers({ toFake: ['Date'], now: new Date(FIXED_NOW) })
  await install()
})

afterEach(() => {
  const testPath = testPathOf()
  const testName = expect.getState().currentTestName ?? ''
  for (const p of pending.values()) {
    const asserted = p.primitive && p.touched.size === 0 ? ['$'] : leafPaths(p.touched)
    results.push({ testPath, testName, module: p.module, fn: p.fn, calls: p.calls, asserted, env: p.env })
  }
  pending = new Map()
})

afterAll(() => {
  const out = process.env.ORRERY_GOLDEN_OUT
  if (!out || results.length === 0) return
  mkdirSync(out, { recursive: true })
  const id = createHash('sha1').update(String(results[0]?.testPath)).digest('hex').slice(0, 10)
  writeFileSync(join(out, `${id}.json`), JSON.stringify(results))
})
