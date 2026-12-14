import { describe, expect, it } from 'vitest'
import type { QaCase, QaScnResult, QaWatchSig, RunDevice, RunLogLine, RunSession } from '@ccm/shared'
import { crashBlocks } from '@features/run'
import { androidDevices, casePrompt, clock, dayOf, failedShots, isPackage, newestCasePackage, scenarioPrompt, sigLines, sigRoot, stampOf, stepStates, timelinePct } from './qaLab'

const LOGCAT = `12-15 10:20:31.000  4321  4321 E AndroidRuntime: FATAL EXCEPTION: main
12-15 10:20:31.000  4321  4321 E AndroidRuntime: Process: com.ex.app, PID: 4321
12-15 10:20:31.000  4321  4321 E AndroidRuntime: java.lang.IllegalStateException: boom
12-15 10:20:31.000  4321  4321 E AndroidRuntime: \tat com.ex.app.MainActivity.onCreate(MainActivity.kt:42)
12-15 10:20:31.000  4321  4321 E AndroidRuntime: \tat android.app.Activity.performCreate(Activity.java:8000)
12-15 10:20:31.000  4321  4321 E AndroidRuntime: \tat android.app.Instrumentation.callActivityOnCreate(Instrumentation.java:1300)
12-15 10:20:31.000  4321  4321 E AndroidRuntime: \tat android.app.ActivityThread.performLaunchActivity(ActivityThread.java:3500)
12-15 10:20:32.000  1000  1100 E ActivityManager: ANR in com.ex.app (com.ex.app/.MainActivity)
12-15 10:20:32.000  1000  1100 E ActivityManager: Reason: Input dispatching timed out
12-15 10:20:33.000  5000  5000 E flutter : [ERROR:flutter/runtime/dart_vm_initializer.cc(41)] Unhandled Exception: Bad state: no element
12-15 10:20:33.000  5000  5000 E flutter : #0      ListBase.first (dart:collection/list.dart:56:7)
12-15 10:20:33.000  5000  5000 E flutter : #1      HomePage.build (package:ex_app/home.dart:12:5)`

const lines = (text: string): RunLogLine[] => text.split('\n').map((t, i) => ({ stream: 'logcat', text: t, at: i }))

describe('crash keys', () => {
  it('match the Rust crash_sig keys for the same logcat fixture', () => {
    expect(crashBlocks(lines(LOGCAT)).map((b) => b.key)).toEqual([
      'android|java.lang.IllegalStateException|com.ex.app.MainActivity.onCreate@MainActivity.kt:42|android.app.Activity.performCreate@Activity.java:8000|android.app.Instrumentation.callActivityOnCreate@Instrumentation.java:1300',
      'anr|ANR in com.ex.app',
      'flutter|Bad state|ListBase.first@dart:collection/list.dart:56|HomePage.build@home.dart:12',
    ])
  })

  it('rebuilds a watched signature into a crash block', () => {
    const sig: QaWatchSig = { key: 'k', kind: 'android', exception: 'E', package: 'com.ex.app', top: [], lines: ['FATAL EXCEPTION: main', 'java.lang.IllegalStateException: boom', '\tat com.ex.app.A.b(A.kt:1)'], count: 2, devices: ['Pixel 7'], first: 1, last: 2 }
    const b = crashBlocks(sigLines(sig))
    expect(b).toHaveLength(1)
    expect(b[0]!.exception).toBe('java.lang.IllegalStateException')
  })
})

const result = (over: Partial<QaScnResult> = {}): QaScnResult => ({ flow: 'home', ok: false, steps: [{ i: 1, op: 'launch', arg: '', ok: true, msg: 'start', ms: 5 }, { i: 2, op: 'waitFor', arg: '{"text":"Start"}', ok: false, msg: 'timeout', ms: 10 }], shots: [{ name: 'home', file: '/p/a.png', baseline: '/p/b.png', diff: '/p/d.png', status: 'DIFF', ratio: 0.05 }, { name: 'ok', file: '/p/o.png', baseline: null, diff: null, status: 'ok', ratio: 0 }], crashes: [], failures: ['step 2 waitFor: timeout'], failShot: '/p/f.png', logFile: '/p/l.txt', logMarks: ['E A: bad'], ...over })

describe('scenario helpers', () => {
  it('maps steps to states', () => {
    expect(stepStates(['launch', 'waitFor', 'shot'], result(), false)).toEqual(['pass', 'fail', 'skip'])
    expect(stepStates(['launch'], null, true)).toEqual(['run'])
    expect(stepStates(['launch'], null, false)).toEqual(['wait'])
  })

  it('shows diffs only for failed shots and builds the agent prompt', () => {
    expect(failedShots(result()).map((s) => s.name)).toEqual(['home'])
    const p = scenarioPrompt(result(), 'Pixel 7', (x) => `@${x}`)
    expect(p).toContain('QA scenario "home" failed on Pixel 7:')
    expect(p).toContain('- step 2 waitFor {"text":"Start"}: timeout')
    expect(p).toContain('@/p/a.png @/p/b.png @/p/d.png')
    expect(p).toContain('Log marks:')
    expect(p.length).toBeLessThanOrEqual(4096)
  })
})

describe('case helpers', () => {
  const c: QaCase = { stamp: '20261215-101010', package: 'com.ex.app', startedAt: 0, endedAt: 65000, durationMs: 65000, device: { label: 'Pixel 7', model: 'Pixel 7', android: '14' }, build: { versionName: '1.4.2', versionCode: '42' }, videos: ['video-1.mp4'], segMs: 180000, marks: [{ ms: 3000, note: 'stuck' }], crashes: [{ key: 'k', kind: 'android', exception: 'E', head: 'E: boom', top: [], count: 2, firstMs: 4000, times: [4000], own: true, lines: [] }], timeline: [], jank: null, note: 'slow', logFile: 'log.txt', logLines: 10, logTruncated: false, dir: '/p/.jin/qa/cases/20261215-101010' }

  it('builds the case prompt with file mentions', () => {
    const p = casePrompt(c, (x) => `@${x}`)
    expect(p).toContain('QA case 20261215-101010: com.ex.app 1.4.2 (42) on Pixel 7, 01:05.')
    expect(p).toContain('@/p/.jin/qa/cases/20261215-101010/case.md')
    expect(p).toContain('- mark 00:03 stuck')
    expect(p).toContain('- crash x2 E: boom (first at 00:04)')
  })

  it('formats time, stamps and positions', () => {
    expect(clock(65_400)).toBe('01:05')
    expect(clock(-5)).toBe('00:00')
    const d = new Date(2026, 11, 5, 9, 8, 7)
    expect(stampOf(d)).toBe('20261205-090807')
    expect(dayOf(d)).toBe('2026-12-05')
    expect(timelinePct(50, 200)).toBe(25)
    expect(timelinePct(500, 200)).toBe(100)
    expect(timelinePct(5, 0)).toBe(0)
  })

  it('picks devices, packages and roots', () => {
    const devs = [{ id: 'a', name: 'A', platform: 'android-arm64', emulator: false, state: 'ready', source: 'flutter' }, { id: 'b', name: 'B', platform: 'android', emulator: false, state: 'offline', source: 'adb' }, { id: 'c', name: 'C', platform: 'web-javascript', emulator: false, state: 'ready', source: 'flutter' }] as RunDevice[]
    expect(androidDevices(devs).map((d) => d.id)).toEqual(['a'])
    const sessions = [{ cwd: '/p', appId: 'com.ex.app', startedAt: 1 }, { cwd: '/q', appId: 'com.other', startedAt: 5 }] as RunSession[]
    expect(newestCasePackage(sessions, (d) => d === '/p')).toBe('com.ex.app')
    expect(sigRoot({ package: 'com.ex.app' } as QaWatchSig, sessions)).toBe('/p')
    expect(sigRoot({ package: 'x.y' } as QaWatchSig, sessions)).toBe('/q')
    expect(sigRoot({ package: null } as QaWatchSig, [])).toBeNull()
    expect(isPackage('com.ex.app') && !isPackage('nodot') && !isPackage('1x.y')).toBe(true)
  })
})
