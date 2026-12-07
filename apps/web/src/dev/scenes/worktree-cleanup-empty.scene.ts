import { waitFor } from './helpers'
import { sweepDialog } from './sweepSeed'
import { defineScene } from './types'

export default defineScene({
  id: 'worktree-cleanup-empty',
  title: 'Clean up worktrees with nothing to clean',
  covers: ['features/git/components/WorktreeSweepDialog'],
  desktop: { wtSweep: () => Promise.resolve({ ok: true, repos: [], idleDays: 14 }) },
  setup: ({ pinia }) => sweepDialog(pinia),
  play: async () => {
    await waitFor(() => !!document.querySelector('[data-sweep-nothing]'))
  },
})
