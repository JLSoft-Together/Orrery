import { computed, ref, watch, type ComputedRef } from 'vue'
import { useI18n } from 'vue-i18n'
import type { IBufferCell } from '@xterm/xterm'
import type { PtyPreset } from '@ccm/shared'
import { desktop } from '../../../../core/lib/desktop'
import { clipboardImageBlob, imageData } from '../../../../core/lib/imageData'
import { hasAttachments, pathsForFiles } from '../../../../core/lib/preview'
import { dragPaths, hasDragPath } from '../../../files/lib/explorer/dragPath'
import { imagePasteKey, usePaneAttachments, type PaneScreen } from '../../../agent-tools/composables/usePaneAttachments'
import { SCAN_ROWS } from '../../../agent-tools/lib/promptAttachments'
import { fromPath, useAttachmentsStore, type NewAttachment } from '../../../agent-tools/stores/attachments'
import { useWorkspaceStore } from '../../stores/workspace'
import type { TermHandles, TermPaneProps } from './types'

export interface TermAttachInputs {
  preset: ComputedRef<PtyPreset>
  cwd: ComputedRef<string | undefined>
  claimInput: () => void
}

export function useTermAttach(props: TermPaneProps, h: TermHandles, o: TermAttachInputs) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  // Attachments tray (agent panes): inserts go through this pane's PTY, the prompt is read back from the screen.
  const attachments = useAttachmentsStore()
  const isWin = desktop?.platform === 'win32'
  const canAttach = computed(() => hasAttachments && o.preset.value !== 'shell')
  const attachOpen = computed(() => canAttach.value && !!attachments.open[props.pane.key])
  const attachCount = computed(() => attachments.live(props.pane.key).length)
  const attachLabel = computed(() => (attachCount.value ? t('workspace.paneHead.attachCount', { label: t('attach.button'), n: attachCount.value }) : t('attach.button')))
  const dropping = ref(false)
  let dragDepth = 0

  function readScreen(): PaneScreen | null {
    const term = h.term
    if (!term) return null
    const b = term.buffer.active
    const rows: string[] = []
    const inverse: { x: number; y: number }[] = []
    let cell: IBufferCell | undefined
    for (let y = 0; y < term.rows; y++) {
      const line = b.getLine(b.baseY + y)
      rows.push(line?.translateToString(true) ?? '')
      if (!line || y < term.rows - SCAN_ROWS) continue
      for (let x = 0; x < line.length; x++) {
        cell = line.getCell(x, cell)
        if (cell?.isInverse()) inverse.push({ x, y })
      }
    }
    return { rows, cursor: { x: b.cursorX, y: b.cursorY }, inverse }
  }

  const att = usePaneAttachments({
    paneKey: () => props.pane.key,
    preset: () => o.preset.value,
    cwd: () => o.cwd.value,
    running: () => props.pane.state === 'running',
    visible: () => props.visible,
    write: (data) => h.conn?.write(data),
    paste: (text) => {
      h.term?.paste(text)
      h.term?.focus()
    },
    screen: readScreen,
    appCursorKeys: () => !!h.term?.modes.applicationCursorKeysMode,
    win: isWin,
    clipboardPixels: async () => {
      const blob = await clipboardImageBlob()
      const img = blob ? await imageData(blob) : null
      return img && { thumb: img.thumb, view: img.view }
    },
  })

  watch(
    () => props.visible,
    (shown) => shown && att.schedule(),
  )

  /** Files from the OS, or paths dragged out of the Explorer. */
  const canDrop = (e: DragEvent): boolean => !!e.dataTransfer?.types.includes('Files') || hasDragPath(e.dataTransfer)

  function onDragEnter(e: DragEvent): void {
    if (!hasAttachments || !canDrop(e) || props.pane.state !== 'running') return
    e.preventDefault()
    dragDepth++
    dropping.value = true
  }

  function onDragOver(e: DragEvent): void {
    if (!dropping.value) return
    e.preventDefault()
    if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy'
  }

  function onDragLeave(): void {
    if (dragDepth && --dragDepth === 0) dropping.value = false
  }

  /** Files carry a path (desktop); images dragged out of a web page have none and travel as pixels. */
  async function onDrop(e: DragEvent): Promise<void> {
    if (!dropping.value) return
    e.preventDefault()
    dragDepth = 0
    dropping.value = false
    workspace.activate(props.pane.key)
    const items: NewAttachment[] = []
    const keep = (it: NewAttachment): boolean => it.kind === 'file' || att.imagesSupported.value || !att.agent.value
    const paths = dragPaths(e.dataTransfer)
    for (const path of paths) {
      const it = fromPath(path, 'drop')
      if (keep(it)) items.push(it)
    }
    const files = paths.length ? [] : Array.from(e.dataTransfer?.files ?? [])
    const filePaths = await pathsForFiles(files)
    for (const [i, file] of files.entries()) {
      const path = filePaths[i]
      if (path) {
        const it = fromPath(path, 'drop')
        if (keep(it)) items.push(it)
      } else if (file.type.startsWith('image/') && att.imagesSupported.value) {
        const img = await imageData(file)
        if (img) items.push({ kind: 'image', name: file.name || t('attach.image'), source: 'drop', ...img })
      }
    }
    if (!items.length) return
    // Shell panes: the path is typed at the prompt, no tray.
    attachments.add(props.pane.key, items, att.agent.value ? undefined : true)
    if (!att.agent.value) attachments.toggle(props.pane.key, false)
  }

  async function paste(textOnly: boolean): Promise<void> {
    o.claimInput()
    // Agents read clipboard images themselves on their paste key (Alt+V on Windows for Claude Code, §11p).
    const key = textOnly ? null : imagePasteKey(o.preset.value, isWin)
    const blob = key ? await clipboardImageBlob() : null
    if (key && blob) {
      const img = await imageData(blob)
      att.notePaste({ kind: 'image', name: t('attach.clipboard'), source: 'paste', thumb: img?.thumb, view: img?.view })
      h.conn?.write(key)
      return
    }
    try {
      const text = await navigator.clipboard.readText()
      if (text) h.term?.paste(text)
    } catch {
      // clipboard permission denied or empty
    }
  }

  function insertImage(): boolean {
    const key = imagePasteKey(o.preset.value, isWin)
    if (!key) return false
    h.conn?.write(key)
    att.notePaste({ kind: 'image', name: t('attach.screenshot'), source: 'paste' })
    return true
  }

  return { attachments, canAttach, attachOpen, attachCount, attachLabel, dropping, att, onDragEnter, onDragOver, onDragLeave, onDrop, paste, insertImage }
}
