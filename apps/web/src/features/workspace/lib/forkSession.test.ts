import { describe, expect, it } from 'vitest'
import { canFork, forkName } from './forkSession'

const ID = '0f8fad5b-d9cb-469f-a165-70867728950e'

describe('canFork', () => {
  it('needs claude or codex and a real session id', () => {
    expect(canFork('claude', ID)).toBe(true)
    expect(canFork('codex', ID)).toBe(true)
    expect(canFork('deepseek', ID)).toBe(false)
    expect(canFork('shell', ID)).toBe(false)
    expect(canFork('claude', undefined)).toBe(false)
    expect(canFork('claude', 'nope')).toBe(false)
    expect(canFork(undefined, ID)).toBe(false)
  })
})

describe('forkName', () => {
  it('adds the suffix and stays inside the host name rule', () => {
    expect(forkName('orrery')).toBe('orrery (fork)')
    expect(forkName("it's a 'test'; rm")).toBe('it s a test rm (fork)')
    expect(forkName('  -- x ')).toBe('x (fork)')
    expect(forkName('a'.repeat(80))!.length).toBeLessThanOrEqual(40)
    expect(forkName('')).toBeUndefined()
    expect(forkName('!!!')).toBeUndefined()
    expect(forkName(null)).toBeUndefined()
  })
})
