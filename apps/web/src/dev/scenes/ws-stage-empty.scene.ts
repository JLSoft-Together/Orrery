import { clickSel } from './helpers'
import { mountStage, STAGE_COVERS, STAGE_DESKTOP, stageSettle } from './stageSeed'
import { defineScene } from './types'

export default defineScene({
  id: 'ws-stage-empty',
  title: 'Workspace stage mode, nothing open, Add project picker open',
  covers: STAGE_COVERS,
  desktop: STAGE_DESKTOP,
  setup: ({ pinia }) => mountStage(pinia, { panes: [] }),
  play: async (root) => {
    await stageSettle()
    await clickSel(root, '[data-stage-add]')
    await new Promise((r) => setTimeout(r, 300))
  },
})
