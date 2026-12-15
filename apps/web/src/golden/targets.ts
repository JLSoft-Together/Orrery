export interface GoldenTargetDef {
  module: string
  tzFree: boolean
  tests: string[]
  fns: string[]
  sourceFile: string
  load: () => Promise<Record<string, unknown>>
}

export const GOLDEN_TARGETS: GoldenTargetDef[] = [
  {
    module: 'commit_graph',
    tzFree: true,
    tests: ['src/features/git/lib/commitGraph.test.ts'],
    fns: ['extendGraph', 'clampLane', 'flatRows', 'graphWidth'],
    sourceFile: 'src/features/git/lib/commitGraph.ts',
    load: () => import('../features/git/lib/commitGraph'),
  },
  {
    module: 'usage',
    tzFree: false,
    tests: ['src/features/usage/stores/usage.test.ts'],
    fns: ['cacheHitRate', 'change', 'driveOf'],
    sourceFile: 'src/features/usage/stores/usage.ts',
    load: () => import('../features/usage/stores/usage'),
  },
  {
    module: 'session_sort',
    tzFree: true,
    tests: [
      'src/features/monitor/lib/lib.test.ts',
      'src/features/monitor/lib/sessionGroups.test.ts',
      'src/features/usage/stores/usage.test.ts',
    ],
    fns: ['sortSessions'],
    sourceFile: 'src/features/monitor/lib/sessionSort.ts',
    load: () => import('../features/monitor/lib/sessionSort'),
  },
  {
    module: 'session_groups',
    tzFree: true,
    tests: ['src/features/monitor/lib/sessionGroups.test.ts'],
    fns: ['groupSessions', 'sameSessionGroups'],
    sourceFile: 'src/core/lib/sessionGroups.ts',
    load: () => import('../core/lib/sessionGroups'),
  },
  {
    module: 'monitor_rows',
    tzFree: false,
    tests: ['src/features/monitor/lib/monitorRows.test.ts'],
    fns: ['monitorGroups', 'endedToday', 'frozenSort', 'longestCommand'],
    sourceFile: 'src/features/monitor/lib/monitorRows.ts',
    load: () => import('../features/monitor/lib/monitorRows'),
  },
  {
    module: 'header_status',
    tzFree: true,
    tests: ['src/features/settings/lib/headerStatus.test.ts'],
    fns: ['worstLimit', 'limitRisk', 'limitsStale'],
    sourceFile: 'src/core/lib/headerStatus.ts',
    load: () => import('../core/lib/headerStatus'),
  },
  {
    module: 'attention',
    tzFree: true,
    tests: ['src/features/monitor/lib/lib.test.ts'],
    fns: ['cacheState'],
    sourceFile: 'src/core/lib/attention.ts',
    load: () => import('../core/lib/attention'),
  },
  {
    module: 'usage_view',
    tzFree: true,
    tests: ['src/golden/usageView.test.ts'],
    fns: ['usageView'],
    sourceFile: 'src/features/usage/stores/usage.ts',
    load: () => import('./usageView'),
  },
  {
    module: 'recap',
    tzFree: false,
    tests: ['src/features/history/lib/recap.test.ts'],
    fns: ['periodDays', 'periodTotals', 'buildRecap'],
    sourceFile: 'src/features/history/lib/recap.ts',
    load: () => import('../features/history/lib/recap'),
  },
  {
    module: 'timeline',
    tzFree: true,
    tests: ['src/features/history/lib/toolTimeline.test.ts'],
    fns: ['spansInWindow', 'laneLayout', 'lanesFor', 'percentile', 'toolStats', 'ticks', 'formatMs'],
    sourceFile: 'src/features/history/lib/toolTimeline.ts',
    load: () => import('../features/history/lib/toolTimeline'),
  },
  {
    module: 'diff',
    tzFree: true,
    tests: [],
    fns: [],
    sourceFile: 'src/features/git/lib/diff.ts',
    load: () => import('../features/git/lib/diff'),
  },
  {
    module: 'diff_blocks',
    tzFree: true,
    tests: ['src/features/git/lib/diffBlocks.test.ts'],
    fns: ['changeBlocks', 'splitModified', 'viewBlocks', 'blockAt', 'blockPatch', 'wordDiff', 'foldRows'],
    sourceFile: 'src/features/git/lib/diffBlocks.ts',
    load: () => import('../features/git/lib/diffBlocks'),
  },
  {
    module: 'split_diff',
    tzFree: true,
    tests: ['src/features/git/lib/splitDiff.test.ts'],
    fns: ['splitModel', 'mapRow', 'connectorPath', 'visibleFragments', 'midRow', 'scrollTopFor'],
    sourceFile: 'src/features/git/lib/splitDiff.ts',
    load: () => import('../features/git/lib/splitDiff'),
  },
  {
    module: 'entities',
    tzFree: true,
    tests: ['src/app/stores/peers.test.ts'],
    fns: ['peerLinkId', 'openedLinkId'],
    sourceFile: 'src/core/stores/peers.ts',
    load: () => import('../core/stores/peers'),
  },
]
