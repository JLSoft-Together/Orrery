import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { nextTick } from 'vue'
import { PANE_LIVE_MAX, type PtyPreset } from '@ccm/shared'

describe('phone commands (ws.* with source phone)', () => {
  let ws: Awaited<ReturnType<typeof boot>>['ws']
  let call: Awaited<ReturnType<typeof boot>>['call']
  let ui: Awaited<ReturnType<typeof boot>>['ui']
  let remote: Awaited<ReturnType<typeof boot>>['remote']
  let busyKeys = new Set<string>()
  const compactStart = vi.fn((_key: string) => true)

  let orreryApi: typeof import('../../../core/composables/useOrreryApi')

  async function boot() {
    vi.resetModules()
    setActivePinia(createPinia())
    ;(window as unknown as { ccmDesktop: unknown }).ccmDesktop = { platform: 'win32', onOrrery: () => undefined }
    vi.doMock('../../agent-tools/composables/useCompact', () => ({ useCompact: () => ({ start: compactStart }) }))
    vi.doMock('../../workspace/composables/usePaneInfo', () => ({ usePaneInfo: () => ({ isBusy: (p: { key: string }) => busyKeys.has(p.key) }) }))
    const phone = await import('./useRemotePhone')
    const orrery = await import('../../../core/composables/useOrreryApi')
    orreryApi = orrery
    const store = await import('../../workspace/stores/workspace')
    const uiStore = await import('../../../core/stores/ui')
    const remoteStore = await import('../stores/remote')
    localStorage.clear()
    sessionStorage.clear()
    phone.installRemotePhone()
    const call = (action: string, cmd: Record<string, unknown>, extra: Record<string, unknown> = {}) =>
      orrery.runOrrery(action, { device: 'Pixel', cmd: { t: action, ...cmd }, ...extra }, { source: 'phone' }) as Promise<Record<string, unknown>>
    return { ws: store.useWorkspaceStore(), call, ui: uiStore.useUiStore(), remote: remoteStore.useRemoteStore() }
  }

  function pane(preset: PtyPreset, cwd: string, id: string) {
    const p = ws.open(preset, cwd)
    ws.update(p.key, { sessionId: `pty-${id}`, terminalId: `term-${id}`, state: 'running' })
    return ws.panes.find((x) => x.key === p.key)!
  }

  const askedTerm = (id: string, since = Date.now() - 10_000, waitingFor = 'Which color?') => ({ id, status: 'waiting', waitingFor, statusSince: new Date(since).toISOString() }) as never

  beforeEach(async () => {
    busyKeys = new Set()
    compactStart.mockReset().mockReturnValue(true)
    localStorage.clear()
    sessionStorage.clear()
    ;({ ws, call, ui, remote } = await boot())
  })

  it('a command typed from the phone marks a shell pane as busy like desktop Enter does', async () => {
    const sh = pane('shell', 'C:\\work\\B', 'sh')
    const ag = pane('claude', 'C:\\work\\A', 'ag')
    const run = (sessionId: string, source = 'phone') => orreryApi.runOrrery('remote.typed', { device: 'Pixel', sessionId }, { source }) as Promise<Record<string, unknown>>
    expect(sh.ranCommand).toBeUndefined()
    expect(await run('pty-sh')).toMatchObject({ ok: true })
    expect(ws.panes.find((p) => p.key === sh.key)?.ranCommand).toBe(true)
    expect(await run('pty-ag')).toMatchObject({ ok: true })
    expect(ws.panes.find((p) => p.key === ag.key)?.ranCommand).toBeUndefined()
    expect(await run('pty-none')).toMatchObject({ ok: false })
    expect(await run('pty-sh', 'mcp')).toMatchObject({ ok: false })
  })

  it('a session rename sent from the phone lands in the remote log', async () => {
    const run = (args: unknown, source = 'phone') => orreryApi.runOrrery('remote.logged', args, { source }) as Promise<Record<string, unknown>>
    expect(await run({ kind: 'alias', device: 'Pixel', alias: 'API work' })).toMatchObject({ ok: true })
    expect(remote.log[0]?.text).toContain('API work')
    expect(await run({ kind: 'alias', device: 'Pixel', alias: '' })).toMatchObject({ ok: true })
    expect(remote.log).toHaveLength(2)
    expect(await run({ kind: 'alias', device: 'Pixel', alias: 'x' }, 'mcp')).toMatchObject({ ok: false })
    expect(await run({ kind: 'other', device: 'Pixel' })).toMatchObject({ ok: false })
  })

  it('open docks into the project tab, keeps the desktop focus and the view, and only submits on request', async () => {
    const a = pane('claude', 'C:\\work\\A', 'a')
    const b = pane('shell', 'C:\\work\\B', 'b')
    ui.setView('monitor')
    expect(ws.activeKey).toBe(b.key)
    const typed = await call('ws.open', { cwd: 'C:\\work\\A', preset: 'codex', prompt: 'hello' })
    expect(typed).toMatchObject({ ok: true })
    const typedPane = ws.panes.find((p) => p.key === typed.paneKey)!
    expect(typedPane).toMatchObject({ preset: 'codex', prefill: 'hello' })
    expect(typedPane.prefillSubmit).toBeUndefined()
    expect(ws.tabOf(typedPane.key)).toBe(ws.tabOf(a.key))
    expect(ws.activeKey).toBe(b.key)
    expect(ui.view).toBe('monitor')
    const sent = await call('ws.open', { cwd: 'C:\\work\\A', preset: 'claude', prompt: 'go', submit: true })
    expect(ws.panes.find((p) => p.key === sent.paneKey)).toMatchObject({ prefill: 'go', prefillSubmit: true })
    expect(ws.activeKey).toBe(b.key)
  })

  it('open refuses past the live-pane limit and a bad session id', async () => {
    for (let i = 0; i < PANE_LIVE_MAX; i++) pane('shell', `C:\\work\\p${i}`, String(i))
    expect(await call('ws.open', { cwd: 'C:\\work\\A', preset: 'claude' })).toEqual({ ok: false, error: 'limit' })
    expect(await call('ws.open', { cwd: 'C:\\work\\A', preset: 'claude', resume: 'nope' })).toEqual({ ok: false, error: 'args' })
  })

  it('close of a busy pane asks the phone and never opens the desktop sheet; the confirmed call closes it', async () => {
    const a = pane('claude', 'C:\\work\\A', 'a')
    busyKeys.add(a.key)
    const ask = await call('ws.close', { paneKey: a.key })
    expect(ask).toMatchObject({ needsConfirm: { ok: expect.any(String), cancel: expect.any(String), title: expect.any(String) } })
    expect(ws.pendingClose).toBeNull()
    expect(ws.panes.some((p) => p.key === a.key)).toBe(true)
    expect(await call('ws.close', { paneKey: a.key }, { confirmed: true })).toEqual({ ok: true })
    expect(ws.pendingClose).toBeNull()
    expect(ws.panes.some((p) => p.key === a.key)).toBe(false)
    expect(ws.closedStack).toHaveLength(1)
  })

  it('close of an idle pane goes straight through, and a missing pane is notFound', async () => {
    const a = pane('shell', 'C:\\work\\A', 'a')
    expect(await call('ws.close', { paneKey: a.key })).toEqual({ ok: true })
    expect(ws.pendingClose).toBeNull()
    expect(await call('ws.close', { paneKey: a.key })).toEqual({ ok: false, error: 'notFound' })
  })

  it('close drops the pane from a desktop sheet that was already open', async () => {
    const a = pane('claude', 'C:\\work\\A', 'a')
    const b = pane('claude', 'C:\\work\\B', 'b')
    busyKeys.add(a.key).add(b.key)
    ws.requestClose([a.key, b.key], (p) => busyKeys.has(p.key))
    expect(ws.pendingClose).toEqual([a.key, b.key])
    await call('ws.close', { paneKey: a.key }, { confirmed: true })
    expect(ws.pendingClose).toEqual([b.key])
    await call('ws.close', { paneKey: b.key }, { confirmed: true })
    expect(ws.pendingClose).toBeNull()
  })

  it('a repeated gateway rid runs once and returns the first result', async () => {
    const { useTerminalsStore } = await import('../../../core/stores/terminals')
    const a = pane('claude', 'C:\\work\\A', 'a')
    useTerminalsStore().byId['term-a'] = { id: 'term-a', status: 'idle' } as never
    const first = await call('ws.send', { paneKey: a.key, text: 'go' }, { rid: 'n1.61' })
    expect(first).toEqual({ ok: true, submitted: true })
    ws.update(a.key, { prefill: undefined, prefillSubmit: undefined })
    expect(await call('ws.send', { paneKey: a.key, text: 'go' }, { rid: 'n1.61' })).toEqual(first)
    expect(a.prefill).toBeUndefined()
    expect(await call('ws.send', { paneKey: a.key, text: 'go' }, { rid: 'n1.62' })).toEqual({ ok: true, submitted: true })
  })

  it('keeps at most the newest rids and forgets them after a minute', async () => {
    const { onceByRid } = await import('./useRemotePhone')
    const { REMOTE_RID_KEEP, REMOTE_RID_TTL_MS } = await import('@ccm/shared')
    const recent = new Map()
    let runs = 0
    const run = () => ({ ok: true as const, n: ++runs })
    for (let i = 0; i <= REMOTE_RID_KEEP; i++) await onceByRid(recent, `r${i}`, run, 1000)
    expect(recent.size).toBe(REMOTE_RID_KEEP)
    await onceByRid(recent, 'r0', run, 1000)
    expect(runs).toBe(REMOTE_RID_KEEP + 2)
    await onceByRid(recent, 'r5', run, 1000)
    expect(runs).toBe(REMOTE_RID_KEEP + 2)
    await onceByRid(recent, 'r5', run, 1000 + REMOTE_RID_TTL_MS)
    expect(runs).toBe(REMOTE_RID_KEEP + 3)
  })

  it('rename and move change state only', async () => {
    const a = pane('claude', 'C:\\work\\A', 'a')
    const b = pane('claude', 'C:\\work\\B', 'b')
    const tabA = ws.tabOf(a.key)!
    const tabB = ws.tabOf(b.key)!
    expect(await call('ws.rename', { tabKey: tabA.key, name: 'Work' })).toEqual({ ok: true })
    expect(tabA.name).toBe('Work')
    expect(await call('ws.rename', { tabKey: 'nope', name: 'x' })).toEqual({ ok: false, error: 'notFound' })
    expect(await call('ws.move', { paneKey: b.key, tabKey: tabA.key })).toEqual({ ok: true })
    expect(ws.tabOf(b.key)).toBe(tabA)
    expect(tabB === tabA || !ws.tabs.includes(tabB)).toBe(true)
    expect(await call('ws.move', { paneKey: 'nope', tabKey: tabA.key })).toEqual({ ok: false, error: 'notFound' })
  })

  it('move goes through the UI next layout tracker so the owner gets the Undo toast', async () => {
    const { workspaceBridge } = await import('../../next/lib/workspaceBridge')
    const a = pane('claude', 'C:\\work\\A', 'a')
    const b = pane('claude', 'C:\\work\\B', 'b')
    const tabA = ws.tabOf(a.key)!
    const kinds: string[] = []
    workspaceBridge.value = { track: (kind: string, change: () => void) => (kinds.push(kind), change()) } as never
    ws.activate(a.key)
    expect(await call('ws.move', { paneKey: b.key, tabKey: tabA.key })).toEqual({ ok: true })
    expect(kinds).toEqual(['phone'])
    expect(ws.tabOf(b.key)).toBe(tabA)
    expect(ws.activeKey).toBe(a.key)
    workspaceBridge.value = null
  })

  it('send submits into an idle and a working agent; text over the limit is refused', async () => {
    const { useTerminalsStore } = await import('../../../core/stores/terminals')
    const a = pane('claude', 'C:\\work\\A', 'a')
    const b = pane('codex', 'C:\\work\\B', 'b')
    useTerminalsStore().byId['term-a'] = { id: 'term-a', status: 'idle' } as never
    useTerminalsStore().byId['term-b'] = { id: 'term-b', status: 'working' } as never
    expect(await call('ws.send', { paneKey: a.key, text: 'go' })).toEqual({ ok: true, submitted: true })
    expect(a.prefill).toBe('go')
    expect(a.prefillSubmit).toBe(true)
    expect(await call('ws.send', { paneKey: b.key, text: 'wait' })).toEqual({ ok: true, submitted: true })
    expect(b.prefillSubmit).toBe(true)
    expect(b.prefillNow).toBe(true)
    expect(await call('ws.send', { paneKey: a.key, text: 'again' })).toEqual({ ok: false, error: 'busy' })
    expect(await call('ws.send', { paneKey: b.key, text: 'x'.repeat(2001) })).toEqual({ ok: false, error: 'args' })
    expect(await call('ws.send', { paneKey: 'gone', text: 'x' })).toEqual({ ok: false, error: 'notFound' })
  })

  it('keys refuses a press whose prompt moved on', async () => {
    const { useTerminalsStore } = await import('../../../core/stores/terminals')
    const a = pane('claude', 'C:\\work\\A', 'a')
    const at = '2026-11-04T10:00:00.000Z'
    useTerminalsStore().byId['term-a'] = { id: 'term-a', status: 'waiting', statusSince: at, waitingFor: 'permission prompt' } as never
    expect(await call('ws.keys', { paneKey: a.key, keys: 'approve', since: Date.parse(at) + 1 })).toEqual({ ok: false, error: 'busy' })
    expect(a.typeKeys).toBeUndefined()
    expect(await call('ws.keys', { paneKey: a.key, keys: 'rm -rf', since: 1 })).toEqual({ ok: false, error: 'args' })
  })

  it('reopen brings the last closed pane back without moving the desktop focus', async () => {
    const a = pane('shell', 'C:\\work\\A', 'a')
    pane('shell', 'C:\\work\\B', 'b')
    ws.requestClose([a.key], () => false)
    const before = ws.activeKey
    const out = await call('ws.reopen', {})
    expect(out).toMatchObject({ ok: true })
    expect(ws.activeKey).toBe(before)
    expect(await call('ws.reopen', {})).toEqual({ ok: false, error: 'notFound' })
  })

  it('compact starts the flow on an agent pane, and refuses a shell or a pane with a pending prompt', async () => {
    const a = pane('claude', 'C:\\work\\A', 'a')
    const s = pane('shell', 'C:\\work\\S', 's')
    expect(await call('ws.compact', { paneKey: a.key })).toEqual({ ok: true })
    expect(compactStart).toHaveBeenCalledWith(a.key)
    expect(await call('ws.compact', { paneKey: s.key })).toEqual({ ok: false, error: 'notFound' })
    ws.update(a.key, { prefill: 'pending' })
    expect(await call('ws.compact', { paneKey: a.key })).toEqual({ ok: false, error: 'busy' })
  })

  it('handoff only prefills the read line of a listed handoff into an agent pane, never submits', async () => {
    const list = vi.fn(async (_cwd: string) => [{ name: 'HANDOFF-2026-12-15.md', modifiedAt: 5, bytes: 1 }])
    ;(window as unknown as { ccmDesktop: Record<string, unknown> }).ccmDesktop.handoffList = list
    const a = pane('claude', 'C:\\work\\A', 'a')
    const s = pane('shell', 'C:\\work\\S', 's')
    expect(await call('ws.handoff', { paneKey: a.key, name: 'HANDOFF-2026-12-15.md' })).toEqual({ ok: true, prefilled: true })
    const now = ws.panes.find((p) => p.key === a.key)!
    expect(now.prefill).toBe('Read .planning/HANDOFF-2026-12-15.md and continue the work from where it stops.')
    expect(now.prefillSubmit).toBeUndefined()
    expect(list).toHaveBeenCalledWith('C:\\work\\A')
    expect(await call('ws.handoff', { paneKey: a.key, name: 'HANDOFF-2026-12-15.md' })).toEqual({ ok: false, error: 'busy' })
    ws.update(a.key, { prefill: undefined })
    expect(await call('ws.handoff', { paneKey: a.key, name: 'HANDOFF-other.md' })).toEqual({ ok: false, error: 'notFound' })
    expect(await call('ws.handoff', { paneKey: s.key, name: 'HANDOFF-2026-12-15.md' })).toEqual({ ok: false, error: 'notFound' })
    expect(await call('ws.handoff', { paneKey: a.key, name: '../HANDOFF.md' })).toEqual({ ok: false, error: 'args' })
    expect(remote.log[0]?.text).toContain('HANDOFF-2026-12-15.md')
  })

  it('merge only types the package merge command into a new shell, never submits, and refuses a bad package', async () => {
    const a = pane('claude', '/work/api', 'a')
    const before = ws.panes.length
    expect(await call('ws.merge', { paneKey: a.key, n: '3' })).toEqual({ ok: true, prefilled: true })
    expect(ws.panes.length).toBe(before + 1)
    const made = ws.panes[ws.panes.length - 1]!
    expect(made.pendingTypeOnly).toBe(true)
    expect(made.pendingCommand).toBe('node ~/.claude/jin/scripts/wp-pane.mjs merge 3 --repo /work/api')
    expect(await call('ws.merge', { paneKey: a.key, n: '3; rm -rf' })).toEqual({ ok: false, error: 'args' })
    expect(await call('ws.merge', { paneKey: 'nope', n: '3' })).toEqual({ ok: false, error: 'notFound' })
    expect(remote.log[0]?.text).toContain('WP-3')
  })

  it('ws.menu answers the live menu through the desktop picker once per rid', async () => {
    const a = pane('claude', 'C:\work\A', 'a')
    const { useMenuQueueStore } = await import('@features/click-menu')
    const { menuSig } = await import('@features/click-menu')
    const queue = useMenuQueueStore()
    const menu = {
      kind: 'permission' as const,
      agent: 'claude' as const,
      items: [
        { index: 1, label: 'Yes', row: 1, selected: true },
        { index: 2, label: 'Other', row: 2, selected: false, isOther: true },
      ],
      highlighted: 1,
      numbered: true,
      confident: true,
      firstRow: 1,
      lastRow: 2,
    }
    const picker = vi.fn(async (_item: { index: number }) => undefined)
    queue.register(a.key, picker)
    queue.report(a.key, { menu, question: 'Proceed?' } as never)
    const sig = menuSig(menu, 'Proceed?')
    expect(await call('ws.menu', { paneKey: a.key, sig: 'ffffffff', index: 1 })).toEqual({ ok: false, error: 'stale' })
    expect(await call('ws.menu', { paneKey: a.key, sig, index: 2 })).toEqual({ ok: false, error: 'invalid' })
    expect(await call('ws.menu', { paneKey: a.key, sig, index: 7 })).toEqual({ ok: false, error: 'notFound' })
    expect(picker).not.toHaveBeenCalled()
    expect(await call('ws.menu', { paneKey: a.key, sig, index: 1 }, { rid: 'r1' })).toEqual({ ok: true })
    expect(await call('ws.menu', { paneKey: a.key, sig, index: 1 }, { rid: 'r1' })).toEqual({ ok: true })
    expect(picker).toHaveBeenCalledTimes(1)
    expect(picker.mock.calls[0]![0]).toMatchObject({ index: 1 })
  })

  it('ws.snooze hides the waiting pane on both snooze systems, clamps minutes, and null undoes it', async () => {
    const { useTerminalsStore } = await import('../../../core/stores/terminals')
    const { isSnoozed } = await import('../../next/lib/railSnooze')
    const { useSnoozeStore } = await import('../../monitor/stores/snooze')
    const a = pane('claude', 'C:\work\A', 'a')
    const b = pane('claude', 'C:\work\B', 'b')
    const at = '2026-11-04T10:00:00.000Z'
    useTerminalsStore().byId['term-a'] = { id: 'term-a', status: 'waiting', statusSince: at, waitingFor: 'permission prompt' } as never
    useTerminalsStore().byId['term-b'] = { id: 'term-b', status: 'working' } as never
    expect(await call('ws.snooze', { paneKey: 'gone', minutes: 15 })).toEqual({ ok: false, error: 'notFound' })
    expect(await call('ws.snooze', { paneKey: b.key, minutes: 15 })).toEqual({ ok: false, error: 'notWaiting' })
    expect(isSnoozed(b.key)).toBe(false)
    const out = await call('ws.snooze', { paneKey: a.key, minutes: 60 })
    expect(out).toMatchObject({ ok: true, minutes: 60 })
    expect(isSnoozed(a.key)).toBe(true)
    expect(await call('ws.snooze', { paneKey: a.key, minutes: 15 })).toMatchObject({ ok: true, minutes: 15 })
    expect(await call('ws.snooze', { paneKey: a.key, minutes: 7 })).toEqual({ ok: false, error: 'args' })
    expect(await call('ws.snooze', { paneKey: a.key, minutes: null })).toEqual({ ok: true, minutes: null })
    expect(isSnoozed(a.key)).toBe(true)
    expect(await call('ws.snooze', { paneKey: a.key, minutes: null })).toEqual({ ok: true, minutes: null })
    expect(isSnoozed(a.key)).toBe(false)
    expect(useSnoozeStore().entries['term-a']).toBeUndefined()
  })

  it('undo after a first snooze clears it, and an undo long after the snooze clears instead of restoring', async () => {
    const { useTerminalsStore } = await import('../../../core/stores/terminals')
    const { isSnoozed } = await import('../../next/lib/railSnooze')
    const a = pane('claude', 'C:\work\A', 'a')
    useTerminalsStore().byId['term-a'] = { id: 'term-a', status: 'waiting', statusSince: '2026-11-04T10:00:00.000Z', waitingFor: 'Which color?' } as never
    await call('ws.snooze', { paneKey: a.key, minutes: 60 })
    vi.useFakeTimers({ toFake: ['Date'] })
    try {
      await call('ws.snooze', { paneKey: a.key, minutes: 15 })
      vi.setSystemTime(Date.now() + 40_000)
      expect(await call('ws.snooze', { paneKey: a.key, minutes: null })).toEqual({ ok: true, minutes: null })
      expect(isSnoozed(a.key)).toBe(false)
    } finally {
      vi.useRealTimers()
    }
  })

  it('a repeated snooze of a failed pane keeps the error max even once its inbox item is hidden', async () => {
    const { useTerminalsStore } = await import('../../../core/stores/terminals')
    const a = pane('claude', 'C:\work\A', 'a')
    useTerminalsStore().byId['term-a'] = { id: 'term-a', status: 'error', statusSince: '2026-11-04T10:00:00.000Z' } as never
    expect(await call('ws.snooze', { paneKey: a.key, minutes: 15 })).toMatchObject({ ok: true, minutes: 15 })
    expect(await call('ws.snooze', { paneKey: a.key, minutes: 60 })).toMatchObject({ ok: true, minutes: 15 })
  })

  it('a snooze lapses when the same pane asks a new question', async () => {
    const { useTerminalsStore } = await import('../../../core/stores/terminals')
    const { isSnoozed } = await import('../../next/lib/railSnooze')
    const a = pane('claude', 'C:\work\A', 'a')
    useTerminalsStore().byId['term-a'] = { id: 'term-a', status: 'waiting', statusSince: '2026-11-04T10:00:00.000Z' } as never
    expect(await call('ws.snooze', { paneKey: a.key, minutes: 15 })).toMatchObject({ ok: true })
    expect(isSnoozed(a.key)).toBe(true)
    useTerminalsStore().byId['term-a'] = { id: 'term-a', status: 'waiting', statusSince: '2026-11-04T10:05:00.000Z' } as never
    await nextTick()
    expect(isSnoozed(a.key)).toBe(false)
  })

  it('reply types into a waiting pane without a menu, refuses a menu, an idle pane and a busy pane', async () => {
    const { useTerminalsStore } = await import('../../../core/stores/terminals')
    const { useMenuQueueStore } = await import('@features/click-menu')
    const a = pane('claude', 'C:\work\A', 'a')
    const b = pane('codex', 'C:\work\B', 'b')
    useTerminalsStore().byId['term-a'] = askedTerm('term-a')
    useTerminalsStore().byId['term-b'] = { id: 'term-b', status: 'idle' } as never
    expect(await call('ws.reply', { paneKey: b.key, text: 'go' })).toEqual({ ok: false, error: 'notWaiting' })
    expect(await call('ws.reply', { paneKey: 'gone', text: 'go' })).toEqual({ ok: false, error: 'notFound' })
    expect(await call('ws.reply', { paneKey: a.key, text: 'x'.repeat(2001) })).toEqual({ ok: false, error: 'args' })
    const pending = call('ws.reply', { paneKey: a.key, text: 'use blue' })
    expect(a.prefill).toBe('use blue')
    expect(a.prefillSubmit).toBe(true)
    expect(a.prefillWaiting).toBe(true)
    expect(a.prefillNow).toBeUndefined()
    ws.update(a.key, { prefill: undefined, prefillSubmit: undefined, prefillWaiting: undefined })
    expect(await pending).toEqual({ ok: true, submitted: true })
    ws.update(a.key, { prefill: 'queued' })
    expect(await call('ws.reply', { paneKey: a.key, text: 'again' })).toEqual({ ok: false, error: 'busy' })
    ws.update(a.key, { prefill: undefined })
    const queue = useMenuQueueStore()
    const menu = { kind: 'permission' as const, agent: 'claude' as const, items: [{ index: 1, label: 'Yes', row: 1, selected: true }], highlighted: 1, numbered: true, confident: true, firstRow: 1, lastRow: 1 }
    queue.register(a.key, vi.fn(async () => undefined))
    queue.report(a.key, { menu, question: 'Proceed?' } as never)
    expect(await call('ws.reply', { paneKey: a.key, text: 'yes' })).toEqual({ ok: false, error: 'useMenu' })
  })

  it('reply gives up and clears its text when the pane stops waiting before it is typed', async () => {
    vi.useFakeTimers()
    try {
      const { useTerminalsStore } = await import('../../../core/stores/terminals')
      const a = pane('claude', 'C:\work\A', 'a')
      useTerminalsStore().byId['term-a'] = askedTerm('term-a', Date.now() - 10_000)
      const pending = call('ws.reply', { paneKey: a.key, text: 'late' })
      useTerminalsStore().byId['term-a'] = { id: 'term-a', status: 'idle' } as never
      await vi.advanceTimersByTimeAsync(3200)
      expect(await pending).toEqual({ ok: false, error: 'notWaiting' })
      expect(a.prefill).toBeUndefined()
      expect(a.prefillWaiting).toBeUndefined()
    } finally {
      vi.useRealTimers()
    }
  })

  it('a replay of the same rid does not type twice', async () => {
    const { useTerminalsStore } = await import('../../../core/stores/terminals')
    const a = pane('claude', 'C:\work\A', 'a')
    useTerminalsStore().byId['term-a'] = askedTerm('term-a')
    const first = call('ws.reply', { paneKey: a.key, text: 'once' }, { rid: 'r9' })
    const second = call('ws.reply', { paneKey: a.key, text: 'once' }, { rid: 'r9' })
    ws.update(a.key, { prefill: undefined, prefillSubmit: undefined, prefillWaiting: undefined })
    expect(await first).toEqual({ ok: true, submitted: true })
    expect(await second).toEqual({ ok: true, submitted: true })
  })

  it('reply never types while any menu entry exists, even a low confidence one the phone cannot see', async () => {
    const { useTerminalsStore } = await import('../../../core/stores/terminals')
    const { useMenuQueueStore } = await import('@features/click-menu')
    const a = pane('claude', 'C:\work\A', 'a')
    useTerminalsStore().byId['term-a'] = askedTerm('term-a')
    const queue = useMenuQueueStore()
    const menu = { kind: 'ask' as const, agent: 'claude' as const, items: [{ index: 1, label: 'Blue', row: 1, selected: true }], highlighted: 1, numbered: true, confident: false, firstRow: 1, lastRow: 1 }
    queue.register(a.key, vi.fn(async () => undefined))
    queue.report(a.key, { menu, question: 'Color?' } as never)
    expect(await call('ws.reply', { paneKey: a.key, text: 'blue' })).toEqual({ ok: false, error: 'useMenu' })
    expect(a.prefill).toBeUndefined()
  })

  it('reply refuses a permission wait, a fresh wait and a wait without a question', async () => {
    const { useTerminalsStore } = await import('../../../core/stores/terminals')
    const a = pane('claude', 'C:\work\A', 'a')
    useTerminalsStore().byId['term-a'] = askedTerm('term-a', Date.now() - 10_000, 'permission prompt')
    expect(await call('ws.reply', { paneKey: a.key, text: 'yes' })).toEqual({ ok: false, error: 'useMenu' })
    useTerminalsStore().byId['term-a'] = askedTerm('term-a', Date.now() - 200)
    expect(await call('ws.reply', { paneKey: a.key, text: 'yes' })).toEqual({ ok: false, error: 'busy' })
    useTerminalsStore().byId['term-a'] = { id: 'term-a', status: 'waiting', statusSince: new Date(Date.now() - 10_000).toISOString() } as never
    expect(await call('ws.reply', { paneKey: a.key, text: 'yes' })).toEqual({ ok: false, error: 'notWaiting' })
    useTerminalsStore().byId['term-a'] = { id: 'term-a', status: 'waiting', waitingFor: 'Which color?' } as never
    expect(await call('ws.reply', { paneKey: a.key, text: 'yes' })).toEqual({ ok: false, error: 'busy' })
    expect(a.prefill).toBeUndefined()
  })

  it('reply is not sent when the pane vanishes or another prefill replaces its text', async () => {
    const { useTerminalsStore } = await import('../../../core/stores/terminals')
    const a = pane('claude', 'C:\work\A', 'a')
    const b = pane('claude', 'C:\work\B', 'b')
    useTerminalsStore().byId['term-a'] = askedTerm('term-a')
    useTerminalsStore().byId['term-b'] = askedTerm('term-b')
    const gone = call('ws.reply', { paneKey: a.key, text: 'one' })
    ws.remove(a.key)
    expect(await gone).toEqual({ ok: false, error: 'notFound' })
    const swapped = call('ws.reply', { paneKey: b.key, text: 'two' })
    ws.update(b.key, { prefill: 'other text' })
    expect(await swapped).toEqual({ ok: false, error: 'busy' })
    expect(ws.panes.find((p) => p.key === b.key)?.prefill).toBe('other text')
  })

  it('reply is not sent when the pane ended and its prefill was dropped', async () => {
    const { useTerminalsStore } = await import('../../../core/stores/terminals')
    const a = pane('claude', 'C:\work\A', 'a')
    useTerminalsStore().byId['term-a'] = askedTerm('term-a')
    const pending = call('ws.reply', { paneKey: a.key, text: 'three' })
    ws.update(a.key, { prefill: undefined, state: 'exited' })
    expect(await pending).toEqual({ ok: false, error: 'notFound' })
  })

  it('every command writes one line to the phone log, and only phone callers may send them', async () => {
    const a = pane('shell', 'C:\\work\\A', 'a')
    await call('ws.close', { paneKey: a.key })
    expect(remote.log).toHaveLength(1)
    expect(remote.log[0]).toMatchObject({ device: 'Pixel', ok: true })
    const orrery = await import('../../../core/composables/useOrreryApi')
    expect(await orrery.runOrrery('ws.reopen', { device: 'x', cmd: { t: 'ws.reopen' } }, { source: 'telegram' })).toEqual({ ok: false, error: 'source' })
    expect(await orrery.runOrrery('ws.reopen', { device: 'x', cmd: { t: 'ws.reopen' } }, { source: 'mcp' })).toEqual({ ok: false, error: 'source' })
  })
})
