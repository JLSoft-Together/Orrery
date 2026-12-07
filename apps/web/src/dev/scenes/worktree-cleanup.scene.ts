import { waitFor } from './helpers'
import { SWEEP_REPOS, sweepDialog } from './sweepSeed'
import { defineScene } from './types'

export default defineScene({
  id: 'worktree-cleanup',
  title: 'Clean up worktrees: dry-run list with evidence, blocked rows with reasons',
  covers: ['features/git/components/WorktreeSweepDialog', 'features/git/lib/gitTools'],
  desktop: { wtSweep: () => Promise.resolve({ ok: true, repos: SWEEP_REPOS, idleDays: 14 }) },
  setup: ({ pinia }) => sweepDialog(pinia),
  play: async () => {
    await waitFor(() => !!document.querySelector('[data-sweep-row]'))
    document.querySelector<HTMLDetailsElement>('[data-sweep-blocked]')?.setAttribute('open', '')
  },
})
