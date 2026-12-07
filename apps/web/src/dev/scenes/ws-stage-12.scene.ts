import { mountWorkspace12, settle } from './workspaceSeed'
import { STAGE_COVERS } from './stageSeed'
import { defineScene } from './types'

export default defineScene({
  id: 'ws-stage-12',
  title: 'WorkspaceView (classic UI) stage mode with the same 12 parked panes as workspace-12-classic',
  covers: STAGE_COVERS,
  setup: ({ pinia }) => mountWorkspace12(pinia, 'classic', 'stage'),
  play: settle,
})
