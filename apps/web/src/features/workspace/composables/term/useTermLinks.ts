import { ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { IDisposable, Terminal } from '@xterm/xterm'
import { isMac } from '../../../../core/lib/platform'
import { createFileLinkProvider, inLinks, joinWrappedLinks, oscLinkUri, selectionText, type LinkOpenOptions, type LinkTarget } from '../../../files/lib/fileLinks'
import { useWorkspaceStore } from '../../stores/workspace'
import { useFileHoverPreview } from '../useFileHoverPreview'
import type { TermHandles, TermPaneProps } from './types'

const OSC_LINKS_MAX = 50
const OSC52_MAX = 1_000_000

export function useTermLinks(props: TermPaneProps, h: TermHandles, o: { cwd: () => string | undefined; openLink: (target: LinkTarget, opts: Partial<LinkOpenOptions>) => void }) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  const linkHint = ref<string | undefined>(undefined)
  // OSC 8 links the program printed (newest last): a selection across a wrapped one copies as one line.
  const oscLinks: string[] = []
  // Full text of the link under the mouse; right-click copies it.
  let hoveredLink: string | null = null

  function rememberLink(uri: string | null): void {
    if (!uri) return
    const at = oscLinks.indexOf(uri)
    if (at >= 0) oscLinks.splice(at, 1)
    oscLinks.push(uri)
    if (oscLinks.length > OSC_LINKS_MAX) oscLinks.shift()
  }

  function clearLinks(): void {
    oscLinks.length = 0
  }

  const fileHover = useFileHoverPreview({
    isMac,
    onOpen: (target) => o.openLink(target, {}),
    onDiff: (root, path) => workspace.openChanges(root, { select: path, split: { key: props.pane.key, dir: 'row' } }),
  })
  watch(
    () => props.focused,
    (on) => on || fileHover.close(),
  )

  function hoverLink(text: string): void {
    hoveredLink = text
    linkHint.value = t('workspace.open.linkHint', { key: isMac ? '⌘' : 'Ctrl' })
  }

  function leaveLink(): void {
    hoveredLink = null
    linkHint.value = undefined
  }

  function copyText(text: string): void {
    void navigator.clipboard.writeText(text).catch(() => undefined)
  }

  function copySelection(): void {
    if (!h.term) return
    copyText(selectionText(h.term, oscLinks))
    h.term.clearSelection()
  }

  // Edit menu / ⌘C reaching xterm's textarea: same text as the Ctrl+C path (xterm's own handler would copy the raw rows).
  function onCopy(e: ClipboardEvent): void {
    if (!h.term?.hasSelection() || !e.clipboardData) return
    e.preventDefault()
    e.stopPropagation()
    e.clipboardData.setData('text/plain', selectionText(h.term, oscLinks))
  }

  // OSC 52: full-screen TUIs (Claude Code /tui fullscreen) select with the mouse themselves and copy through the terminal. Write only; a read request ('?') is ignored.
  function onOsc52(data: string): boolean {
    const b64 = data.slice(data.indexOf(';') + 1)
    if (!b64 || b64 === '?' || b64.length > OSC52_MAX) return true
    try {
      const bytes = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0))
      copyText(joinWrappedLinks(new TextDecoder().decode(bytes), inLinks(oscLinks)))
    } catch {
      // not base64
    }
    return true
  }

  function onContextMenu(e: MouseEvent): void {
    if (!hoveredLink) return
    e.preventDefault()
    copyText(hoveredLink)
  }

  function onOsc8(data: string): boolean {
    rememberLink(oscLinkUri(data))
    return false
  }

  function provider(term: Terminal): IDisposable {
    return term.registerLinkProvider(
      createFileLinkProvider(term, {
        cwd: o.cwd,
        isMac,
        onOpen: (target, opts) => o.openLink(target, opts),
        onHover: (target, event) => (hoverLink(target.kind === 'url' ? target.url : target.path), fileHover.hover(target, event)),
        onLeave: () => (leaveLink(), fileHover.leave()),
      }),
    )
  }

  return { linkHint, fileHover, hoverLink, leaveLink, copySelection, onCopy, onOsc52, onOsc8, onContextMenu, clearLinks, provider }
}
