import { onScopeDispose, shallowRef } from 'vue'
import { changesFile, readFile } from '../../../core/lib/preview'
import type { LinkTarget } from '../../files/lib/fileLinks'
import { fileLabel, gitPill, HOVER_DELAY_MS, HOVER_GRACE_MS, isSecretPath, lineWindow, placePopover, unavailableOf, type GitPill, type PreviewPlacement, type PreviewRow, type Unavailable } from '../../files/lib/hoverPreview'

type FileTarget = Extract<LinkTarget, { kind: 'file' }>

export interface HoverPreview {
  path: string
  label: string
  line?: number
  loading: boolean
  pill: GitPill | null
  root?: string
  rows: PreviewRow[]
  unavailable: Unavailable | null
  place: PreviewPlacement
}

export interface HoverPreviewOptions {
  isMac: boolean
  onOpen: (target: FileTarget) => void
  onDiff: (root: string, path: string) => void
}

export function useFileHoverPreview(opts: HoverPreviewOptions) {
  const preview = shallowRef<HoverPreview | null>(null)
  let pending: { target: FileTarget; x: number; y: number } | null = null
  let showTimer: ReturnType<typeof setTimeout> | null = null
  let graceTimer: ReturnType<typeof setTimeout> | null = null
  let seq = 0
  let listening = false

  const clearTimers = (): void => {
    if (showTimer) clearTimeout(showTimer)
    if (graceTimer) clearTimeout(graceTimer)
    showTimer = graceTimer = null
  }

  const onKey = (e: KeyboardEvent): void => {
    if (e.key === 'Escape') return close()
    if (pending && !preview.value && (opts.isMac ? e.key === 'Meta' : e.key === 'Control')) show()
  }
  const listen = (on: boolean): void => {
    if (on === listening) return
    listening = on
    const act = on ? window.addEventListener.bind(window) : window.removeEventListener.bind(window)
    act('keydown', onKey, true)
    act('wheel', close as EventListener, { capture: true, passive: true })
    act('blur', close)
  }

  function close(): void {
    seq++
    clearTimers()
    pending = null
    preview.value = null
    listen(false)
  }

  function show(): void {
    if (!pending) return
    if (showTimer) clearTimeout(showTimer)
    showTimer = null
    const { target, x, y } = pending
    const mine = ++seq
    const base = { path: target.path, label: fileLabel(target.path), line: target.line, pill: null, rows: [], place: placePopover(x, y, window.innerWidth, window.innerHeight) }
    if (isSecretPath(target.path)) {
      preview.value = { ...base, loading: false, unavailable: 'secret' }
      return
    }
    preview.value = { ...base, loading: true, unavailable: null }
    void Promise.all([readFile(target.path).catch(() => null), changesFile(target.path).catch(() => null)]).then(([view, changes]) => {
      if (mine !== seq || !preview.value) return
      const unavailable = unavailableOf(view)
      preview.value = {
        ...base,
        loading: false,
        unavailable,
        rows: unavailable || !view?.text ? [] : lineWindow(view.text, target.line),
        pill: changes ? gitPill(changes) : null,
        root: changes?.ok ? changes.root : undefined,
      }
    })
  }

  function hover(target: LinkTarget, event: MouseEvent): void {
    if (target.kind !== 'file') return
    if (graceTimer) clearTimeout(graceTimer)
    graceTimer = null
    if (preview.value?.path === target.path && preview.value.line === target.line) return
    if (preview.value) close()
    pending = { target, x: event.clientX, y: event.clientY }
    listen(true)
    if (opts.isMac ? event.metaKey : event.ctrlKey) show()
    else showTimer = setTimeout(show, HOVER_DELAY_MS)
  }

  function leave(): void {
    if (showTimer) clearTimeout(showTimer)
    showTimer = null
    if (!preview.value) return close()
    if (graceTimer) clearTimeout(graceTimer)
    graceTimer = setTimeout(close, HOVER_GRACE_MS)
  }

  function keep(): void {
    if (graceTimer) clearTimeout(graceTimer)
    graceTimer = null
  }

  function open(): void {
    const p = preview.value
    if (p) opts.onOpen({ kind: 'file', path: p.path, line: p.line })
    close()
  }

  function diff(): void {
    const p = preview.value
    if (p?.root) opts.onDiff(p.root, p.path)
    close()
  }

  function copy(): void {
    const p = preview.value
    if (p) void navigator.clipboard.writeText(p.path).catch(() => undefined)
    close()
  }

  onScopeDispose(close)
  return { preview, hover, leave, keep, close, open, diff, copy }
}
