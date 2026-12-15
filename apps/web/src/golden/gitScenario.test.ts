import { describe, expect, it } from 'vitest'
import { checkScenario, cleanupScenario, phoneScenario } from './gitScenario'

const ok = { ok: true as const, path: 'C:\\w\\wt', cleanup: [] as string[] }
const panes = [
  { key: 'p1', cwd: 'C:\\w\\wt' },
  { key: 'p2', cwd: 'C:\\w\\other' },
]

describe('cleanup worktree scenarios', () => {
  it('closes only the worktree panes and reports the branch deleted', async () => {
    expect(await cleanupScenario({ check: ok, panes, removes: [{ t: 'wt.removed', branch: 'deleted' }] })).toMatchInlineSnapshot(`
      {
        "log": [
          [
            "check",
            "root",
            "feat",
          ],
          [
            "close",
            [
              "p1",
            ],
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
        ],
        "outcome": {
          "branch": "deleted",
          "detail": undefined,
          "ok": true,
          "path": "C:\\w\\wt",
        },
      }
    `)
  })
  it('stops before touching anything when the check refuses', async () => {
    expect(await cleanupScenario({ check: { ok: false, error: 'dirty' }, panes, removes: [null] })).toMatchInlineSnapshot(`
      {
        "log": [
          [
            "check",
            "root",
            "feat",
          ],
        ],
        "outcome": {
          "detail": undefined,
          "error": "dirty",
          "ok": false,
          "step": "check",
        },
      }
    `)
  })
  it('stops on a cleanup timeout', async () => {
    expect(await cleanupScenario({ check: { ...ok, cleanup: ['docker compose down'] }, run: { ok: false, error: 'timeout', detail: 'docker compose down' }, panes, removes: [null] })).toMatchInlineSnapshot(`
      {
        "log": [
          [
            "check",
            "root",
            "feat",
          ],
          [
            "run",
            "root",
            "feat",
          ],
        ],
        "outcome": {
          "detail": "docker compose down",
          "error": "timeout",
          "ok": false,
          "step": "cleanup",
        },
      }
    `)
  })
  it('runs the cleanup commands then removes', async () => {
    expect(await cleanupScenario({ check: { ...ok, cleanup: ['a', 'b'] }, panes, removes: [{ t: 'wt.removed' }] })).toMatchInlineSnapshot(`
      {
        "log": [
          [
            "check",
            "root",
            "feat",
          ],
          [
            "run",
            "root",
            "feat",
          ],
          [
            "close",
            [
              "p1",
            ],
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
        ],
        "outcome": {
          "branch": "none",
          "detail": undefined,
          "ok": true,
          "path": "C:\\w\\wt",
        },
      }
    `)
  })
  it('retries a busy remove twice then succeeds', async () => {
    expect(await cleanupScenario({ check: ok, panes, removes: [{ t: 'wt.error', code: 'busy' }, { t: 'wt.error', code: 'busy' }, { t: 'wt.removed' }] })).toMatchInlineSnapshot(`
      {
        "log": [
          [
            "check",
            "root",
            "feat",
          ],
          [
            "close",
            [
              "p1",
            ],
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
          [
            "wait",
            400,
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
          [
            "wait",
            400,
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
        ],
        "outcome": {
          "branch": "none",
          "detail": undefined,
          "ok": true,
          "path": "C:\\w\\wt",
        },
      }
    `)
  })
  it('gives up with busy after the retries', async () => {
    expect(await cleanupScenario({ check: ok, panes, removes: [{ t: 'wt.error', code: 'busy' }] })).toMatchInlineSnapshot(`
      {
        "log": [
          [
            "check",
            "root",
            "feat",
          ],
          [
            "close",
            [
              "p1",
            ],
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
          [
            "wait",
            400,
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
          [
            "wait",
            400,
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
          [
            "wait",
            400,
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
          [
            "wait",
            400,
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
          [
            "wait",
            400,
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
          [
            "wait",
            400,
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
          [
            "wait",
            400,
          ],
        ],
        "outcome": {
          "detail": undefined,
          "error": "busy",
          "ok": false,
          "step": "remove",
        },
      }
    `)
  })
  it('reports a kept branch with the git detail', async () => {
    expect(await cleanupScenario({ check: ok, panes, removes: [{ t: 'wt.removed', branch: 'kept', branchDetail: 'not fully merged' }] })).toMatchInlineSnapshot(`
      {
        "log": [
          [
            "check",
            "root",
            "feat",
          ],
          [
            "close",
            [
              "p1",
            ],
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
        ],
        "outcome": {
          "branch": "kept",
          "detail": "not fully merged",
          "ok": true,
          "path": "C:\\w\\wt",
        },
      }
    `)
  })
  it('maps every remove error code', async () => {
    const out = []
    for (const code of ['dirty', 'main', 'busy2', 'unknown', 'notRepo', 'noGit', 'git', 'zzz']) {
      out.push(await cleanupScenario({ check: ok, panes, removes: [{ t: 'wt.error', code, detail: `d-${code}` }] }))
    }
    expect(out.map((r) => r.outcome)).toMatchInlineSnapshot(`
      [
        {
          "detail": "d-dirty",
          "error": "dirty",
          "ok": false,
          "step": "remove",
        },
        {
          "detail": "d-main",
          "error": "main",
          "ok": false,
          "step": "remove",
        },
        {
          "detail": "d-busy2",
          "error": "failed",
          "ok": false,
          "step": "remove",
        },
        {
          "detail": "d-unknown",
          "error": "unknown",
          "ok": false,
          "step": "remove",
        },
        {
          "detail": "d-notRepo",
          "error": "not-repo",
          "ok": false,
          "step": "remove",
        },
        {
          "detail": "d-noGit",
          "error": "git",
          "ok": false,
          "step": "remove",
        },
        {
          "detail": "d-git",
          "error": "git",
          "ok": false,
          "step": "remove",
        },
        {
          "detail": "d-zzz",
          "error": "failed",
          "ok": false,
          "step": "remove",
        },
      ]
    `)
  })
  it('fails when remove returns nothing', async () => {
    expect(await cleanupScenario({ check: ok, panes, removes: [null] })).toMatchInlineSnapshot(`
      {
        "log": [
          [
            "check",
            "root",
            "feat",
          ],
          [
            "close",
            [
              "p1",
            ],
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
        ],
        "outcome": {
          "detail": undefined,
          "error": "failed",
          "ok": false,
          "step": "remove",
        },
      }
    `)
  })
  it('matches panes by live cwd, file path and root with mixed slashes', async () => {
    const many = [
      { key: 'a', cwd: 'C:\\w\\wt\\' },
      { key: 'b', liveCwd: 'c:/w/wt/sub' },
      { key: 'c', path: 'C:\\w\\wt\\x.ts' },
      { key: 'd', root: 'C:/w/wt' },
      { key: 'e', cwd: 'C:\\w\\wt2' },
      { key: 'f' },
    ]
    expect(await cleanupScenario({ check: ok, panes: many, removes: [{ t: 'wt.removed' }] })).toMatchInlineSnapshot(`
      {
        "log": [
          [
            "check",
            "root",
            "feat",
          ],
          [
            "close",
            [
              "a",
              "b",
              "c",
              "d",
            ],
          ],
          [
            "remove",
            "root",
            "C:\\w\\wt",
          ],
        ],
        "outcome": {
          "branch": "none",
          "detail": undefined,
          "ok": true,
          "path": "C:\\w\\wt",
        },
      }
    `)
  })
})

describe('check run scenarios', () => {
  it('reports running then pass for exit 0', async () => {
    expect(await checkScenario({ dir: '/wt/s1', script: 'npm run qa', head: 'abc1234', result: { code: 0 } })).toMatchInlineSnapshot(`
      {
        "launched": [
          "npm run qa",
        ],
        "live": false,
        "notified": 0,
        "reports": [
          [
            "running",
            "abc1234",
          ],
          [
            "pass",
            "abc1234",
          ],
        ],
        "state": "pass",
      }
    `)
  })
  it('reports fail for a non-zero exit', async () => {
    expect(await checkScenario({ dir: '/wt/s2', script: 'npm run qa', head: 'abc1234', result: { code: 2 } })).toMatchInlineSnapshot(`
      {
        "launched": [
          "npm run qa",
        ],
        "live": false,
        "notified": 0,
        "reports": [
          [
            "running",
            "abc1234",
          ],
          [
            "fail",
            "abc1234",
          ],
        ],
        "state": "fail",
      }
    `)
  })
  it('goes idle when the terminal closed before a result', async () => {
    expect(await checkScenario({ dir: '/wt/s3', script: 'npm run qa', head: 'abc1234', result: null })).toMatchInlineSnapshot(`
      {
        "launched": [
          "npm run qa",
        ],
        "live": false,
        "notified": 0,
        "reports": [
          [
            "running",
            "abc1234",
          ],
          [
            "idle",
            "abc1234",
          ],
        ],
        "state": "idle",
      }
    `)
  })
  it('goes idle when launching throws', async () => {
    expect(await checkScenario({ dir: '/wt/s4', script: 'x', head: 'abc1234', result: { code: 0 }, launchThrows: true })).toMatchInlineSnapshot(`
      {
        "launched": [],
        "live": false,
        "notified": 0,
        "reports": [
          [
            "running",
            "abc1234",
          ],
          [
            "idle",
            "abc1234",
          ],
        ],
        "state": "idle",
      }
    `)
  })
  it('does nothing without HEAD', async () => {
    expect(await checkScenario({ dir: '/wt/s5', script: 'x', head: '', result: { code: 0 } })).toMatchInlineSnapshot(`
      {
        "launched": [],
        "live": false,
        "notified": 0,
        "reports": [],
        "state": "idle",
      }
    `)
  })
  it('does nothing for a blank script', async () => {
    expect(await checkScenario({ dir: '/wt/s6', script: '  ', head: 'abc1234', result: { code: 0 }, subscribers: 1 })).toMatchInlineSnapshot(`
      {
        "launched": [],
        "live": false,
        "notified": 0,
        "reports": [],
        "state": "idle",
      }
    `)
  })
  it('tells every subscriber when the run ends', async () => {
    expect(await checkScenario({ dir: '/wt/s7', script: 'x', head: 'abc1234', result: { code: 0 }, subscribers: 3 })).toMatchInlineSnapshot(`
      {
        "launched": [
          "x",
        ],
        "live": false,
        "notified": 3,
        "reports": [
          [
            "running",
            "abc1234",
          ],
          [
            "pass",
            "abc1234",
          ],
        ],
        "state": "pass",
      }
    `)
  })
  it('skips subscribers that unsubscribed', async () => {
    expect(await checkScenario({ dir: '/wt/s8', script: 'x', head: 'abc1234', result: { code: 0 }, subscribers: 2, unsubscribe: true })).toMatchInlineSnapshot(`
      {
        "launched": [
          "x",
        ],
        "live": false,
        "notified": 0,
        "reports": [
          [
            "running",
            "abc1234",
          ],
          [
            "pass",
            "abc1234",
          ],
        ],
        "state": "pass",
      }
    `)
  })
})

describe('phone check start scenarios', () => {
  it('starts the check when everything is ready', async () => {
    expect(await phoneScenario({ dir: '/wt/q1', integration: true, script: 'npm run qa' })).toMatchInlineSnapshot(`
      {
        "launched": [
          "npm run qa",
        ],
        "result": {
          "ok": true,
          "started": true,
        },
      }
    `)
  })
  it('refuses when shell integration is off', async () => {
    expect(await phoneScenario({ dir: '/wt/q2', integration: false, script: 'npm run qa' })).toMatchInlineSnapshot(`
      {
        "launched": [],
        "result": {
          "error": "integration",
          "ok": false,
        },
      }
    `)
  })
  it('refuses when the checklist is unavailable', async () => {
    expect(await phoneScenario({ dir: '/wt/q3', integration: true, script: null })).toMatchInlineSnapshot(`
      {
        "launched": [],
        "result": {
          "error": "unavailable",
          "ok": false,
        },
      }
    `)
  })
  it('refuses a blank script', async () => {
    expect(await phoneScenario({ dir: '/wt/q4', integration: true, script: '  ' })).toMatchInlineSnapshot(`
      {
        "launched": [],
        "result": {
          "error": "script",
          "ok": false,
        },
      }
    `)
  })
})
