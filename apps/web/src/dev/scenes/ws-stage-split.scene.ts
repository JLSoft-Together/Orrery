import { mountStage, PAIR, STAGE_COVERS, STAGE_DESKTOP, stageSettle } from './stageSeed'
import { defineScene } from './types'

export default defineScene({
  id: 'ws-stage-split',
  title: 'Workspace stage mode, two panes side by side, both rows marked',
  covers: STAGE_COVERS,
  desktop: STAGE_DESKTOP,
  setup: ({ pinia }) => mountStage(pinia, { panes: PAIR, active: 'poker-1', count: 2, pair: { left: 'poker-1', right: 'poker-2' } }),
  play: stageSettle,
})
