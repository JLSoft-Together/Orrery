import { mountWorkspace12, settle, WORKSPACE_COVERS } from './workspaceSeed'
import { defineScene } from './types'

export default defineScene({
  id: 'workspace-12-classic',
  title: 'WorkspaceView (classic UI) with one tab of 12 parked terminal panes (3 rows x 4)',
  covers: WORKSPACE_COVERS,
  setup: ({ pinia }) => mountWorkspace12(pinia, 'classic'),
  play: settle,
})
