import { mountWorkspaceEmpty, settle, WORKSPACE_COVERS } from './workspaceSeed'
import { defineScene } from './types'

export default defineScene({
  id: 'workspace-empty',
  title: 'WorkspaceView with no tabs: empty state with the launch picker',
  covers: WORKSPACE_COVERS,
  setup: ({ pinia }) => mountWorkspaceEmpty(pinia),
  play: settle,
})
