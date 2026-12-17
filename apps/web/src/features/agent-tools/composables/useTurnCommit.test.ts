import { describe, expect, it, vi, beforeEach } from 'vitest'
import { ref } from 'vue'

const m = vi.hoisted(() => ({
  gitStage: vi.fn(),
  gitUnstage: vi.fn(),
  gitCommit: vi.fn(),
  gitPush: vi.fn(),
  gitPushPreview: vi.fn(),
  changesStatus: vi.fn(),
}))
vi.mock('../../../core/lib/preview', () => m)

const { useTurnCommit } = await import('./useTurnCommit')

const make = (message = 'Fix quota bar', paths = ['a.ts', 'b.ts']) => {
  const msg = ref(message)
  return { msg, c: useTurnCommit({ root: () => 'F:/work/x', paths: () => paths, scan: () => true, message: msg }) }
}

beforeEach(() => {
  for (const f of Object.values(m)) f.mockReset()
  m.gitStage.mockResolvedValue({ ok: true })
  m.gitCommit.mockResolvedValue({ ok: true, hash: 'abcdef123456', subject: 'Fix quota bar' })
  m.changesStatus.mockResolvedValue({ ok: true, branch: 'main' })
  m.gitPushPreview.mockResolvedValue({ ok: true, remote: 'origin', branch: 'main', hasUpstream: true, remotes: ['origin'] })
  m.gitPush.mockResolvedValue({ ok: true })
})

describe('useTurnCommit', () => {
  it('does nothing until a button is pressed', () => {
    make()
    expect(m.gitStage).not.toHaveBeenCalled()
    expect(m.gitCommit).not.toHaveBeenCalled()
    expect(m.gitPush).not.toHaveBeenCalled()
  })

  it('cannot commit with an empty message or no files', async () => {
    const empty = make('  ')
    expect(empty.c.canCommit.value).toBe(false)
    await empty.c.submit(false)
    expect(m.gitCommit).not.toHaveBeenCalled()
    const none = make('x', [])
    expect(none.c.canCommit.value).toBe(false)
    await none.c.submit(false)
    expect(m.gitStage).not.toHaveBeenCalled()
  })

  it('stages the turn files and commits only on submit', async () => {
    const { c } = make()
    await c.submit(false)
    expect(m.gitStage).toHaveBeenCalledWith('F:/work/x', ['a.ts', 'b.ts'])
    expect(m.gitCommit).toHaveBeenCalledWith('F:/work/x', 'Fix quota bar', false, { scan: true })
    expect(m.gitPush).not.toHaveBeenCalled()
    expect(c.committed.value).toBe(true)
    expect(c.notice.value).toMatchObject({ ok: true, key: 'workspace.commit.done' })
  })

  it('commit and push pushes the current branch', async () => {
    const { c } = make()
    await c.submit(true)
    expect(m.gitPush).toHaveBeenCalledWith('F:/work/x', 'refs/heads/main', 'origin', 'main', false, { scan: true })
    expect(c.notice.value).toMatchObject({ ok: true, key: 'v117commit.pushed' })
  })

  it('a failed commit reports the error and does not push', async () => {
    m.gitCommit.mockResolvedValue({ ok: false, error: 'hook', detail: 'lint' })
    const { c } = make()
    await c.submit(true)
    expect(c.committed.value).toBe(false)
    expect(c.notice.value).toMatchObject({ ok: false, key: 'workspace.commit.error.hook', params: { detail: 'lint' } })
    expect(m.gitPush).not.toHaveBeenCalled()
  })

  it('keeps the commit when the repo has no remote', async () => {
    m.gitPushPreview.mockResolvedValue({ ok: false, error: 'no-remote' })
    const { c } = make()
    await c.submit(true)
    expect(c.committed.value).toBe(true)
    expect(c.notice.value).toMatchObject({ ok: false, key: 'workspace.log.branches.error.no-remote' })
    expect(m.gitPush).not.toHaveBeenCalled()
  })

  it('a failed stage stops before the commit', async () => {
    m.gitStage.mockResolvedValue({ ok: false, error: 'denied' })
    const { c } = make()
    await c.submit(false)
    expect(m.gitCommit).not.toHaveBeenCalled()
    expect(c.notice.value).toMatchObject({ ok: false, key: 'workspace.commit.error.denied' })
  })

  it('push retry after a push failure does not commit twice', async () => {
    m.gitPush.mockResolvedValueOnce({ ok: false, error: 'auth' })
    const { c } = make()
    await c.submit(true)
    expect(c.notice.value).toMatchObject({ ok: false, key: 'workspace.log.branches.error.auth' })
    await c.submit(true)
    expect(m.gitCommit).toHaveBeenCalledTimes(1)
    expect(m.gitPush).toHaveBeenCalledTimes(2)
  })

  it('a secret block waits for the user and proceeds with the scan off', async () => {
    m.gitCommit.mockResolvedValueOnce({ ok: false, error: 'secrets', hits: [{ path: 'a.ts', line: 1, kind: 'github', masked: 'ghp_***' }] })
    const { c } = make()
    await c.submit(false)
    expect(c.block.value).not.toBeNull()
    expect(c.committed.value).toBe(false)
    c.proceed(false)
    await vi.waitFor(() => expect(c.committed.value).toBe(true))
    expect(m.gitCommit).toHaveBeenLastCalledWith('F:/work/x', 'Fix quota bar', false, { scan: false })
  })

  it('detached HEAD commits but skips the push', async () => {
    m.changesStatus.mockResolvedValue({ ok: true, branch: null })
    const { c } = make()
    await c.submit(true)
    expect(c.committed.value).toBe(true)
    expect(c.notice.value).toMatchObject({ ok: false, key: 'v117commit.noBranch' })
  })

  it('pushes the hash the preview named', async () => {
    m.gitPushPreview.mockResolvedValue({ ok: true, head: 'aaa111', remote: 'origin', branch: 'main', hasUpstream: true, remotes: ['origin'] })
    const { c } = make()
    await c.submit(true)
    expect(m.gitPush).toHaveBeenCalledWith('F:/work/x', 'refs/heads/main', 'origin', 'main', false, { scan: true, head: 'aaa111' })
  })

  it('push anyway keeps the hash that was held and does not push a newer one', async () => {
    m.gitPushPreview.mockResolvedValueOnce({ ok: true, head: 'aaa111', remote: 'origin', branch: 'main', hasUpstream: true, remotes: ['origin'] })
    m.gitPushPreview.mockResolvedValueOnce({ ok: true, head: 'bbb222', remote: 'origin', branch: 'main', hasUpstream: true, remotes: ['origin'] })
    m.gitPush.mockResolvedValueOnce({ ok: false, error: 'secrets', hits: [], scanError: 'partial', scanned: 200, truncated: true })
    m.gitPush.mockResolvedValueOnce({ ok: false, error: 'stale' })
    const { c } = make()
    await c.submit(true)
    expect(c.block.value).not.toBeNull()
    c.proceed(true)
    await vi.waitFor(() => expect(m.gitPush).toHaveBeenCalledTimes(2))
    expect(m.gitPush).toHaveBeenLastCalledWith('F:/work/x', 'refs/heads/main', 'origin', 'main', false, { scan: false, head: 'aaa111' })
    await vi.waitFor(() => expect(c.notice.value).toMatchObject({ ok: false, key: 'workspace.log.branches.error.stale' }))
    expect(c.block.value).toBeNull()
  })

  it('a stale answer to a first push asks to check again and pushes nothing else', async () => {
    m.gitPushPreview.mockResolvedValue({ ok: true, head: 'aaa111', remote: 'origin', branch: 'main', hasUpstream: true, remotes: ['origin'] })
    m.gitPush.mockResolvedValueOnce({ ok: false, error: 'stale' })
    const { c } = make()
    await c.submit(true)
    expect(m.gitPush).toHaveBeenCalledTimes(1)
    expect(c.notice.value).toMatchObject({ ok: false, key: 'workspace.log.branches.error.stale' })
  })
})
