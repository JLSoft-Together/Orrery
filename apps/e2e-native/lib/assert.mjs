import { isDeepStrictEqual } from 'node:util'

export class ExpectError extends Error {
  constructor(message) {
    super(message)
    this.name = 'ExpectError'
  }
}

const show = (v) => {
  try {
    return JSON.stringify(v)
  } catch {
    return String(v)
  }
}

function build(actual, negate) {
  const check = (ok, msg) => {
    if (negate ? ok : !ok) throw new ExpectError(`${negate ? 'not ' : ''}${msg}`)
  }
  return {
    toBe: (e) => check(Object.is(actual, e), `expected ${show(actual)} toBe ${show(e)}`),
    toEqual: (e) => check(isDeepStrictEqual(actual, e), `expected ${show(actual)} toEqual ${show(e)}`),
    toBeTruthy: () => check(Boolean(actual), `expected ${show(actual)} truthy`),
    toBeFalsy: () => check(!actual, `expected ${show(actual)} falsy`),
    toContain: (e) => check(actual != null && actual.includes(e), `expected ${show(actual)} toContain ${show(e)}`),
    toMatch: (re) => check(re.test(String(actual)), `expected ${show(actual)} toMatch ${re}`),
    toBeGreaterThan: (n) => check(actual > n, `expected ${show(actual)} > ${n}`),
    toBeLessThan: (n) => check(actual < n, `expected ${show(actual)} < ${n}`),
    toBeLessThanOrEqual: (n) => check(actual <= n, `expected ${show(actual)} <= ${n}`),
    toHaveLength: (n) => check(actual != null && actual.length === n, `expected length ${actual?.length} toBe ${n}`),
  }
}

export function expect(actual) {
  const base = build(actual, false)
  base.not = build(actual, true)
  return base
}

export async function expectRejects(promise, code) {
  try {
    await promise
  } catch (e) {
    if (code && e.code !== code) throw new ExpectError(`expected error ${code}, got ${e.code || e.message}`)
    return e
  }
  throw new ExpectError(`expected rejection${code ? ` ${code}` : ''}`)
}
