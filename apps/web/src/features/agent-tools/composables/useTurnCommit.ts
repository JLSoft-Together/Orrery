import { computed, ref, shallowRef, type Ref } from 'vue'
import { changesStatus, gitCommit, gitPush, gitPushPreview, gitStage, gitUnstage, type SecretBlock } from '../../../core/lib/preview'
import { isEmptyBlock, isSecretBlock, withoutPath } from '../../secretGuard/secretGuard'

export interface TurnCommitNotice {
  ok: boolean
  key: string
  params?: Record<string, unknown>
}

export interface TurnCommitDeps {
  root: () => string
  paths: () => string[]
  scan: () => boolean
  message: Ref<string>
}

export function useTurnCommit(deps: TurnCommitDeps) {
  const busy = ref(false)
  const committed = ref(false)
  const notice = ref<TurnCommitNotice | null>(null)
  const block = shallowRef<SecretBlock | null>(null)
  const blockMode = ref<'commit' | 'push'>('commit')
  const unstaging = ref<string | null>(null)
  const guardNote = ref<{ key: string; path: string } | null>(null)
  const heldHead = ref<string | null>(null)

  const canCommit = computed(() => !busy.value && !committed.value && !!deps.message.value.trim() && deps.paths().length > 0)

  async function pushNow(root: string, force: boolean): Promise<void> {
    const status = await changesStatus(root)
    if (!status.ok || !status.branch) {
      notice.value = { ok: false, key: 'v117commit.noBranch' }
      return
    }
    const ref = `refs/heads/${status.branch}`
    const preview = await gitPushPreview(root, ref)
    if (!preview.ok) {
      notice.value = { ok: false, key: `workspace.log.branches.error.${preview.error}`, params: { name: status.branch } }
      return
    }
    const head = force && heldHead.value ? heldHead.value : preview.head
    const res = await gitPush(root, ref, preview.remote, preview.branch, !preview.hasUpstream, { scan: deps.scan() && !force, ...(head ? { head } : {}) })
    if (isSecretBlock(res)) {
      blockMode.value = 'push'
      guardNote.value = null
      heldHead.value = head ?? null
      block.value = res
      return
    }
    heldHead.value = null
    notice.value = res.ok
      ? { ok: true, key: 'v117commit.pushed', params: { target: `${preview.remote}/${preview.branch}` } }
      : { ok: false, key: `workspace.log.branches.error.${res.error}`, params: { name: `${preview.remote}/${preview.branch}` } }
  }

  async function submit(push: boolean, force = false): Promise<void> {
    if (busy.value) return
    const root = deps.root()
    const text = deps.message.value.trim()
    if (!text) return
    busy.value = true
    notice.value = null
    try {
      if (!committed.value) {
        const paths = deps.paths()
        if (!paths.length) {
          notice.value = { ok: false, key: 'v117commit.noFiles' }
          return
        }
        const staged = await gitStage(root, paths)
        if (!staged.ok) {
          notice.value = { ok: false, key: `workspace.commit.error.${staged.error}`, params: { detail: staged.detail ?? '' } }
          return
        }
        const res = await gitCommit(root, text, false, { scan: deps.scan() && !force })
        if (isSecretBlock(res)) {
          blockMode.value = 'commit'
          guardNote.value = null
          block.value = res
          return
        }
        if (!res.ok) {
          if (res.error !== 'cancelled') notice.value = { ok: false, key: `workspace.commit.error.${res.error}`, params: { detail: res.detail ?? '' } }
          return
        }
        committed.value = true
        notice.value = { ok: true, key: 'workspace.commit.done', params: { hash: res.hash.slice(0, 7), subject: res.subject } }
      }
      if (push) await pushNow(root, force)
    } finally {
      busy.value = false
    }
  }

  function proceed(push: boolean): void {
    const mode = blockMode.value
    if (mode === 'commit') heldHead.value = null
    block.value = null
    void submit(push || mode === 'push', true)
  }

  async function unstage(path: string): Promise<void> {
    const root = deps.root()
    unstaging.value = path
    const res = await gitUnstage(root, [path])
    unstaging.value = null
    const cur = block.value
    if (!cur) return
    if (!res.ok) {
      guardNote.value = { key: 'secretGuard.unstageFailed', path }
      return
    }
    const next = withoutPath(cur, path)
    if (isEmptyBlock(next)) {
      block.value = null
      return
    }
    block.value = next
    guardNote.value = { key: 'secretGuard.unstaged', path }
  }

  return { busy, committed, notice, block, blockMode, unstaging, guardNote, canCommit, submit, proceed, unstage }
}
