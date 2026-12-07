import type { Terminal } from '@xterm/xterm'
import type { PtyConnection } from '../../lib/ptyClient'
import type { Pane } from '../../stores/workspace'

export interface TermPaneProps {
  pane: Pane
  visible: boolean
  focused: boolean
  multi: boolean
  zoomed: boolean
  hiddenCount: number
  dim: boolean
  grouped?: boolean
}

export interface TermHandles {
  term: Terminal | null
  conn: PtyConnection | null
}
