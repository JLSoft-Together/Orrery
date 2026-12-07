import { clickSel } from './helpers'
import { mountStage, PAIR, STAGE_COVERS, STAGE_DESKTOP, stageSettle } from './stageSeed'
import { defineScene } from './types'

export default defineScene({
  id: 'ws-stage-grid-toggle',
  title: 'Workspace stage with 2 panes, Grid pressed: back to the old grid, same layout',
  covers: STAGE_COVERS,
  desktop: STAGE_DESKTOP,
  setup: ({ pinia }) => mountStage(pinia, { panes: PAIR, active: 'poker-1', count: 2, pair: { left: 'poker-1', right: 'poker-2' } }),
  play: async (root) => {
    await stageSettle()
    await clickSel(root, '[data-stage-seg] [data-value="grid"]')
    await new Promise((r) => setTimeout(r, 400))
  },
})
