import { useWorkspaceStore } from '../../workspace/stores/workspace'

export const CODEX_REVIEW_COMMAND = 'codex review --uncommitted'

export function useCodexReview() {
  const workspace = useWorkspaceStore()

  function start(root: string): boolean {
    const pane = workspace.launch('shell', root)
    if (!pane) return false
    workspace.update(pane.key, { typeKeys: `${CODEX_REVIEW_COMMAND}\r` })
    return true
  }

  return { start }
}
