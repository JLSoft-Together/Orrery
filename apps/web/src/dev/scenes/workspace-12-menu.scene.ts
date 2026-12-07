import { clickSel } from './helpers'
import { mountWorkspace12, settle, WORKSPACE_COVERS } from './workspaceSeed'
import { defineScene } from './types'

export default defineScene({
  id: 'workspace-12-menu',
  title: 'WorkspaceView (classic UI) with 12 panes, the new-tab launch menu open from the tab strip',
  covers: WORKSPACE_COVERS,
  setup: ({ pinia }) => mountWorkspace12(pinia, 'classic'),
  play: async (root) => {
    await settle()
    await clickSel(root, '[data-next-tabs] [data-tour="ws-new"], [data-tab-row] [data-tour="ws-new"]')
    await settle()
  },
})
