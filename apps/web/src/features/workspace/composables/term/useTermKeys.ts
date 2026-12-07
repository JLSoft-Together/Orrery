import type { ComputedRef, Ref } from 'vue'
import type { PtyPreset } from '@ccm/shared'
import { isMac } from '../../../../core/lib/platform'
import { isTermPaletteChord } from '../../../shortcuts/paletteChord'
import { historyKey, markKeyAction } from '../../lib/workspaceKeys'
import { newlineFor } from '../../lib/termKeys'
import type { TermHandles } from './types'

export interface TermKeyInputs {
  parked: ComputedRef<boolean>
  isShell: ComputedRef<boolean>
  preset: ComputedRef<PtyPreset>
  marksOn: Ref<boolean>
  canHistory: ComputedRef<boolean>
  wake: () => void
  claimInput: () => void
  toggleBookmark: () => void
  jumpBookmark: (dir: 1 | -1) => void
  jumpMark: (dir: 1 | -1) => boolean
  openHistory: () => Promise<void>
  openFind: () => Promise<void>
  noteSubmit: () => void
  paste: (textOnly: boolean) => Promise<void>
  copySelection: () => void
}

const MODIFIER_KEYS = new Set(['Shift', 'Control', 'Alt', 'Meta', 'CapsLock', 'AltGraph', 'Dead'])

export function termKeyHandler(h: TermHandles, o: TermKeyInputs): (e: KeyboardEvent) => boolean {
  return (e) => {
    if (e.type !== 'keydown') return true
    if (o.parked.value) {
      if (e.key === 'Enter' && !e.shiftKey && !e.ctrlKey && !e.altKey && !e.metaKey) o.wake()
      return false
    }
    if (isTermPaletteChord(e, isMac)) return false
    if (!MODIFIER_KEYS.has(e.key)) o.claimInput()
    if (o.isShell.value && o.marksOn.value) {
      const markKey = markKeyAction(e, isMac)
      if (markKey) {
        e.preventDefault()
        if (markKey.t === 'toggle') o.toggleBookmark()
        else o.jumpBookmark(markKey.dir)
        return false
      }
      if (o.canHistory.value && historyKey(e, isMac)) {
        e.preventDefault()
        void o.openHistory()
        return false
      }
    }
    const newline = newlineFor(e, o.preset.value)
    if (newline) {
      e.preventDefault()
      h.conn?.write(newline)
      return false
    }
    // Plain Ctrl+F stays with the shell (readline forward-char).
    if (e.code === 'KeyF' && !e.altKey && (isMac ? e.metaKey && !e.ctrlKey && !e.shiftKey : e.ctrlKey && e.shiftKey && !e.metaKey)) {
      e.preventDefault()
      void o.openFind()
      return false
    }
    if (e.key === 'Enter' && !e.shiftKey && !e.ctrlKey && !e.altKey && !e.metaKey) o.noteSubmit()
    if (o.marksOn.value && (e.key === 'ArrowUp' || e.key === 'ArrowDown') && !e.altKey && !e.shiftKey && (isMac ? e.metaKey && !e.ctrlKey : e.ctrlKey && !e.metaKey)) {
      if (o.jumpMark(e.key === 'ArrowUp' ? -1 : 1)) {
        e.preventDefault()
        return false
      }
    }
    // ⌘V is image-aware too (xterm's own paste only knows text).
    if (isMac && e.metaKey && !e.ctrlKey && !e.altKey && e.key.toLowerCase() === 'v') {
      e.preventDefault()
      void o.paste(e.shiftKey)
      return false
    }
    const key = e.key.toLowerCase()
    if (key === 'c' && !e.altKey && (isMac ? e.metaKey && !e.ctrlKey : e.ctrlKey) && h.term?.hasSelection()) {
      e.preventDefault()
      o.copySelection()
      return false
    }
    if (isMac) return true
    if (e.ctrlKey && !e.altKey && key === 'v') {
      e.preventDefault()
      void o.paste(e.shiftKey)
      return false
    }
    return true
  }
}
