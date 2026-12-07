import { MULTI, mountStage, STAGE_COVERS, STAGE_DESKTOP, stageSettle } from './stageSeed'
import { defineScene } from './types'

export default defineScene({
  id: 'ws-stage-multi',
  title: 'Workspace stage mode, 3 projects, Needs you pinned on top, one large pane',
  covers: STAGE_COVERS,
  desktop: STAGE_DESKTOP,
  setup: ({ pinia }) => mountStage(pinia, { panes: MULTI, active: 'ios-1' }),
  play: stageSettle,
})
