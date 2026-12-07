import { nextTick, onBeforeUnmount, ref } from 'vue'
import type { SearchAddon } from '@xterm/addon-search'
import { registerSnapshot } from '../../lib/paneSnapshots'
import type { HiddenOutput } from '../../lib/termBuffer'
import { registerTermSource, type FindSeed, type RevealTarget } from '../../../termSearch/registry'
import { MAX_ROWS, type TermDump, type TermRow } from '../../../termSearch/search'
import type { TermHandles, TermPaneProps } from './types'

export function useTermFind(props: TermPaneProps, h: TermHandles, output: HiddenOutput) {
  const findOpen = ref(false)
  const find = ref<{ focus: () => void } | null>(null)
  const findSeed = ref<FindSeed | null>(null)
  const searchAddon = ref<SearchAddon | null>(null)

  async function openFind(): Promise<void> {
    findOpen.value = true
    await nextTick()
    find.value?.focus()
  }

  function closeFind(): void {
    findOpen.value = false
    h.term?.focus()
  }

  const offSnapshot = registerSnapshot(props.pane.key, (n) => {
    output.flush()
    const b = h.term?.buffer.active
    if (!b) return []
    // A margin above the cursor row so trailing blank screen rows can be trimmed.
    const end = b.baseY + b.cursorY + 1
    const out: string[] = []
    for (let y = Math.max(0, end - n - 8); y < end; y++) out.push(b.getLine(y)?.translateToString(true) ?? '')
    return out
  })
  onBeforeUnmount(offSnapshot)

  function dumpTerm(): TermDump | null {
    const term = h.term
    const b = term?.buffer.active
    if (!term || !b) return null
    const end = b.length
    const start = Math.max(0, end - MAX_ROWS)
    const rows: TermRow[] = []
    for (let y = start; y < end; y++) {
      const line = b.getLine(y)
      const next = y + 1 < end ? b.getLine(y + 1) : undefined
      rows.push({ text: line?.translateToString(!next?.isWrapped) ?? '', wrapped: !!line?.isWrapped })
    }
    return { rows, firstRow: start, cols: term.cols }
  }

  function afterFlush(fn: () => void): void {
    let done = false
    let timer: ReturnType<typeof setTimeout> | null = null
    const run = (): void => {
      if (done) return
      done = true
      if (timer) clearTimeout(timer)
      fn()
    }
    timer = setTimeout(run, 1500)
    output.flush(run)
  }

  async function revealMatch(target: RevealTarget): Promise<void> {
    await nextTick()
    afterFlush(() => {
      const term = h.term
      if (!term || target.row >= term.buffer.active.length) return
      term.scrollToLine(Math.max(0, target.row - Math.floor(term.rows / 2)))
      term.select(target.col, target.row, target.len)
      findSeed.value = { query: target.query, caseSensitive: target.caseSensitive, regex: target.regex, n: (findSeed.value?.n ?? 0) + 1 }
      findOpen.value = true
    })
  }

  const offTermSource = registerTermSource(props.pane.key, {
    read: () => new Promise((resolve) => (h.term ? afterFlush(() => resolve(dumpTerm())) : resolve(null))),
    reveal: (target) => void revealMatch(target),
  })
  onBeforeUnmount(offTermSource)

  return { findOpen, find, findSeed, searchAddon, openFind, closeFind }
}
