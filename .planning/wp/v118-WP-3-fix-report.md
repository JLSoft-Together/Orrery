# v118-WP-3-fix report
1 high StageList focus: FIXED StageList.vue (activate() focuses inside withViewTransition callback after activate).
2 Alt+Arrow/swap stage: FIXED useWorkspaceKeys.ts (stageNeighbour between stageShown, swap no-op, multiPane true when 2 shown); deps stageOn/stageShown added in useWorkspaceView.ts.
3 zoom in stage: FIXED useWorkspaceKeys.ts (ignored while stageOn).
4 StageSeg said: FIXED WorkspaceTabBar.vue @said="announce"; useWorkspaceView returns announce.
5 stale pair: FIXED lib/stage.ts (sidePick fallback, optional recent passed from useCanvasLayout) + stores/stage.ts (watch prunes dead pair keys). Old test "left=right" updated to expect 2 panes.
6 StageSeg count mismatch: FIXED StageSeg.vue (compare mode/count, not derived seg).
7 PaneHeader menu split/zoom in stage: DEFERRED (zoom entry already hidden since multi=false in stage; split routing needs useHeadContext change).
8 drag unmount: FIXED useStageDrag.ts cancel() + StageList onBeforeUnmount.
9 tokens: FIXED StageRow/StageList (rounded-inner, text-2xs); RailRow/RailClusterView arbitrary values left (pre-existing, rail).
10 minus glyph: FIXED StageRow.vue (U+2212).
11 diff chip narrow: FIXED PaneHeader.vue (shrink, hidden below 220px container).
12 file >400 lines: DEFERRED (no split this round).
13 railMenu cross-feature import: DEFERRED (move canonicalMenu to core/lib/menu next release).
New tests: lib/stage.test.ts (3), composables/view/useWorkspaceKeys.test.ts (2), stores/stage.test.ts (prune).
Test: npx vitest run src/features/workspace src/features/rail -> 740 pass, 1 fail (workspaceLinksTurn cold-import 5s timeout, unrelated; passes alone with --testTimeout=40000). vue-tsc typecheck: clean.
Commit msg: fix(workspace): stage mode focus after pick, Alt+Arrow/zoom in stage, live pair fallback, seg announce and count, drag cleanup, diff chip tokens
