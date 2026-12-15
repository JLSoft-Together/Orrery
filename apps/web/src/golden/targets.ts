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
