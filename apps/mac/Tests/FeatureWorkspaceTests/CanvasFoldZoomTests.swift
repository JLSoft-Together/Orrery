import XCTest
import OrreryBridge
@testable import FeatureWorkspace

@MainActor
final class CanvasFoldZoomTests: XCTestCase {
    private func defaults() -> UserDefaults {
        UserDefaults(suiteName: "ws.fold.\(UUID().uuidString)")!
    }

    private func model(cwds: [String], defaults: UserDefaults? = nil) -> WorkspaceModel {
        let m = WorkspaceModel(defaults: defaults ?? self.defaults())
        m.layout.openShell(title: "g0", cwd: cwds[0])
        for (i, cwd) in cwds.dropFirst().enumerated() { m.layout.splitRight(title: "g\(i + 1)", cwd: cwd) }
        return m
    }

    func testFoldedFrameBecomesStripAndHidesPanes() {
        let m = model(cwds: ["/p", "/q"])
        let first = m.layout.groups[0].id, second = m.layout.groups[1].id
        XCTAssertEqual(m.layout.tree?.frames.count, 2)
        let open = CanvasGeometry.layout(tree: m.layout.tree, size: CGSize(width: 1000, height: 600), gap: 1)
        XCTAssertEqual(Set(open.panes.keys), [first, second])
        XCTAssertEqual(open.dividers.count, 1)
        XCTAssertTrue(open.folded.isEmpty)

        m.toggleFold(project: "/p")
        let folded = CanvasGeometry.layout(tree: m.layout.tree, size: CGSize(width: 1000, height: 600), gap: 1)
        XCTAssertEqual(Set(folded.panes.keys), [second])
        XCTAssertEqual(folded.folded, ["/p"])
        XCTAssertTrue(folded.dividers.isEmpty)
        let strip = folded.frames["/p"]!
        XCTAssertEqual(strip.width, CanvasGeometry.foldStripWidth, accuracy: 1.5)
        XCTAssertTrue(CanvasGeometry.isStrip(strip))
        XCTAssertGreaterThan(folded.frames["/q"]!.width, 900)
    }

    func testToggleFoldRoundTripAndLastFrameGuard() {
        let m = model(cwds: ["/p", "/q"])
        let before = m.layout.tree
        m.toggleFold(project: "/p")
        XCTAssertEqual(m.layout.tree?.frames.first { $0.project == "/p" }?.folded, true)
        let folded = m.layout.tree
        m.toggleFold(project: "/q")
        XCTAssertEqual(m.layout.tree, folded)
        m.toggleFold(project: "/p")
        XCTAssertEqual(m.layout.tree, before)
        m.toggleFold(project: "/missing")
        XCTAssertEqual(m.layout.tree, before)
    }

    func testFoldingFocusedFrameMovesFocus() {
        let m = model(cwds: ["/p", "/q"])
        let first = m.layout.groups[0].id, second = m.layout.groups[1].id
        XCTAssertEqual(m.layout.focusedGroup?.id, second)
        m.toggleFold(project: "/q")
        XCTAssertEqual(m.layout.focusedGroup?.id, first)
    }

    func testFoldSurvivesSnapshotOfTreeAndSettle() {
        let m = model(cwds: ["/p", "/q", "/r"])
        m.toggleFold(project: "/q")
        m.layout.settleFrames()
        XCTAssertEqual(m.layout.tree?.frames.first { $0.project == "/q" }?.folded, true)
        XCTAssertEqual(m.layout.tree?.hasFolded, true)
    }

    func testZoomToggleHiddenCountAndAutoClear() {
        let m = model(cwds: ["/p", "/p", "/p"])
        let focused = m.layout.focusedGroup!
        XCTAssertNil(m.zoomActiveId)
        m.toggleZoom()
        XCTAssertEqual(m.zoomActiveId, focused.id)
        XCTAssertEqual(m.zoomHidden(tabId: focused.active!.id), 2)
        XCTAssertEqual(m.zoomHidden(tabId: m.layout.groups[0].active!.id), 0)
        let zoomed = CanvasGeometry.zoomed(key: focused.id, size: CGSize(width: 800, height: 500))
        XCTAssertEqual(zoomed.panes[focused.id], CGRect(x: 0, y: 0, width: 800, height: 500))
        XCTAssertTrue(zoomed.dividers.isEmpty)
        m.toggleZoom()
        XCTAssertNil(m.zoomActiveId)
        m.toggleZoom()
        m.layout.focus(group: m.layout.groups[0].id)
        XCTAssertNil(m.zoomActiveId)
        XCTAssertNil(m.zoomedGroupId)
    }

    func testZoomNeedsGridAndMultipleGroups() {
        let single = model(cwds: ["/p"])
        single.toggleZoom()
        XCTAssertNil(single.zoomActiveId)
        let m = model(cwds: ["/p", "/p"])
        m.toggleZoom()
        XCTAssertNotNil(m.zoomActiveId)
        m.setSeg(.one)
        XCTAssertNil(m.zoomActiveId)
        m.setSeg(.grid)
        XCTAssertNotNil(m.zoomActiveId)
        m.layout.close(m.layout.groups[0].tabs[0].id)
        XCTAssertNil(m.zoomActiveId)
    }

    func testDimRulesAndPersistence() {
        let d = defaults()
        let m = model(cwds: ["/p", "/p"], defaults: d)
        let focused = m.layout.focusedGroup!.id
        let other = m.layout.groups.first { $0.id != focused }!.id
        XCTAssertFalse(m.dimInactive)
        XCTAssertFalse(m.isDimmed(group: other))
        m.toggleDim()
        XCTAssertTrue(m.isDimmed(group: other))
        XCTAssertFalse(m.isDimmed(group: focused))
        m.toggleZoom()
        XCTAssertFalse(m.isDimmed(group: other))
        m.toggleZoom()
        XCTAssertTrue(WorkspaceModel(defaults: d).dimInactive)
        XCTAssertEqual(d.string(forKey: WorkspaceModel.dimKey), "1")
        let single = model(cwds: ["/p"])
        single.toggleDim()
        XCTAssertFalse(single.isDimmed(group: single.layout.groups[0].id))
    }

    func testFocusAndSwapNeighborOnGrid() {
        let m = model(cwds: ["/p", "/p", "/p"])
        let ids = m.layout.groups.map(\.id)
        m.layout.focus(group: ids[1])
        m.focusNeighbor(.right)
        XCTAssertEqual(m.layout.focusedGroup?.id, ids[2])
        m.focusNeighbor(.right)
        XCTAssertEqual(m.layout.focusedGroup?.id, ids[2])
        m.layout.focus(group: ids[1])
        m.swapNeighbor(.left)
        XCTAssertEqual(m.layout.tree?.leaves.first, ids[1])
        XCTAssertTrue(m.canUndoLayout)
        m.setSeg(.one)
        m.layout.focus(group: ids[0])
        let before = m.layout.focusedGroup?.id
        m.focusNeighbor(.right)
        XCTAssertEqual(m.layout.focusedGroup?.id, before)
    }

    func testNextGroupOrderAndPaneLayoutActions() {
        let m = model(cwds: ["/p", "/p"])
        let ids = m.layout.groups.map(\.id)
        XCTAssertEqual(m.nextGroup(from: ids[0]), ids[1])
        XCTAssertEqual(m.nextGroup(from: ids[1]), ids[0])
        let tab = m.layout.groups[0].active!
        m.runPaneLayout(.swap, tab: tab)
        XCTAssertEqual(m.layout.tree?.leaves, [ids[1], ids[0]])
        m.runPaneLayout(.focus, tab: tab)
        XCTAssertEqual(m.layout.focusedGroup?.id, ids[1])
        m.runPaneLayout(.zoom, tab: tab)
        XCTAssertEqual(m.zoomActiveId, ids[0])
        m.runPaneLayout(.splitDown, tab: tab)
        XCTAssertEqual(m.layout.groups.count, 3)
        XCTAssertNil(m.zoomActiveId)
        let down = m.layout.groups.last!.id
        XCTAssertEqual(m.layout.tree?.neighbor(of: ids[0], .down), down)
    }

    func testPaneLayoutContextItems() {
        func ids(_ c: PaneLayoutContext) -> [PaneLayoutAction] { c.items.map(\.action) }
        XCTAssertEqual(ids(PaneLayoutContext(multi: false, zoomed: false, canDetach: false)), [.splitRight, .splitDown, .close])
        XCTAssertEqual(ids(PaneLayoutContext(multi: true, zoomed: false, canDetach: true)), [.splitRight, .splitDown, .focus, .swap, .zoom, .detach, .close])
        XCTAssertEqual(ids(PaneLayoutContext(multi: false, zoomed: true, canDetach: false)), [.splitRight, .splitDown, .zoom, .close])
        let seps = PaneLayoutContext(multi: true, zoomed: false, canDetach: false).items.filter(\.separatorBefore).map(\.action)
        XCTAssertEqual(seps, [.focus, .zoom])
    }

    func testPaneLayoutContextForTab() {
        let m = model(cwds: ["/p", "/p"])
        let tab = m.layout.groups[0].active!
        XCTAssertEqual(m.paneLayoutContext(for: tab), PaneLayoutContext(multi: true, zoomed: false, canDetach: false))
        m.layout.focus(group: m.layout.groups[0].id)
        m.layout.openShell(title: "extra", cwd: "/p")
        XCTAssertTrue(m.paneLayoutContext(for: tab).canDetach)
        m.setSeg(.one)
        XCTAssertFalse(m.paneLayoutContext(for: tab).multi)
    }
}

final class SplitHintTests: XCTestCase {
    private func panes(_ sizes: [(CGFloat, CGFloat)]) -> [SplitHint.PaneSize] {
        sizes.enumerated().map { SplitHint.PaneSize(key: "k\($0.offset)", width: $0.element.0, height: $0.element.1) }
    }

    func testNeedsFivePanesAndPositiveSizes() {
        XCTAssertNil(SplitHint.suggestion(panes([(100, 100), (100, 100), (100, 100), (100, 100)])))
        XCTAssertNil(SplitHint.suggestion(panes([(400, 300), (400, 300), (400, 300), (400, 300), (0, 300)])))
        XCTAssertNil(SplitHint.suggestion(panes(Array(repeating: (500, 300), count: 6))))
    }

    func testSubsetOrLastHalf() {
        let some = panes([(500, 300), (500, 300), (300, 300), (500, 100), (500, 300)])
        XCTAssertEqual(SplitHint.suggestion(some), ["k2", "k3"])
        let all = panes(Array(repeating: (300, 150), count: 5))
        XCTAssertEqual(SplitHint.suggestion(all), ["k3", "k4"])
    }

    func testHintOnlyForSubsetAndSkipped() {
        let some = panes([(500, 300), (500, 300), (300, 300), (500, 100), (500, 300)])
        let sig = SplitHint.signature(["b", "a"])
        XCTAssertEqual(sig, "a,b")
        XCTAssertEqual(SplitHint.hint(panes: some, skipped: [], signature: sig), SplitHint.Hint(total: 5, keys: ["k2", "k3"]))
        XCTAssertNil(SplitHint.hint(panes: some, skipped: [sig], signature: sig))
        let all = panes(Array(repeating: (300, 150), count: 5))
        XCTAssertEqual(SplitHint.hint(panes: all, skipped: [], signature: sig), SplitHint.Hint(total: 5, keys: ["k3", "k4"]))
        let roomy = panes(Array(repeating: (500, 300), count: 5))
        XCTAssertNil(SplitHint.hint(panes: roomy, skipped: [], signature: sig))
    }

    func testSkipMemoryCapAndCodec() {
        var list: [String] = []
        for i in 0..<250 { list = SplitHint.addSkipped(list, "s\(i)") }
        XCTAssertEqual(list.count, SplitHint.skipMax)
        XCTAssertEqual(list.first, "s50")
        XCTAssertEqual(SplitHint.addSkipped(["a", "b"], "a"), ["b", "a"])
        XCTAssertEqual(SplitHint.parseSkipped(SplitHint.encode(["x", "y"])), ["x", "y"])
        XCTAssertEqual(SplitHint.parseSkipped("garbage"), [])
        XCTAssertEqual(SplitHint.parseSkipped(nil), [])
    }

    @MainActor
    func testModelSkipPersists() {
        let d = UserDefaults(suiteName: "ws.hint.\(UUID().uuidString)")!
        let m = WorkspaceModel(defaults: d)
        m.skipSplitHint("sig")
        XCTAssertEqual(m.splitHintSkipped, ["sig"])
        XCTAssertEqual(WorkspaceModel(defaults: d).splitHintSkipped, ["sig"])
        m.layout.openShell(title: "a", cwd: "/p")
        m.layout.splitRight(title: "b", cwd: "/p")
        m.acceptSplitHint()
        XCTAssertEqual(m.seg, .two)
    }
}

@MainActor
final class CanvasExternalDropTests: XCTestCase {
    private func model(groups: Int) -> WorkspaceModel {
        let m = WorkspaceModel(defaults: UserDefaults(suiteName: "ws.drop.\(UUID().uuidString)")!)
        m.layout.openShell(title: "g0", cwd: "/p")
        for i in 1..<max(groups, 1) { m.layout.splitRight(title: "g\(i)", cwd: "/p") }
        return m
    }

    func testPayloadParse() {
        XCTAssertEqual(CanvasDropPayload.parse(CanvasDropPayload.tabPayload("t3")), .tab("t3"))
        XCTAssertEqual(CanvasDropPayload.parse("ws.file:/a/b.swift"), .file("/a/b.swift"))
        XCTAssertEqual(CanvasDropPayload.parse("project:p:/work/x"), .project("/work/x"))
        XCTAssertNil(CanvasDropPayload.parse("project:p:m1|/work/x"))
        XCTAssertNil(CanvasDropPayload.parse("project:m:machine"))
        XCTAssertNil(CanvasDropPayload.parse("ws.tab:"))
        XCTAssertNil(CanvasDropPayload.parse("hello"))
        XCTAssertNil(CanvasDropPayload.parse("kit.tab:t1"))
    }

    func testZoneHitUsesCompassTiles() {
        let r = CGRect(x: 0, y: 0, width: 500, height: 600)
        let c = CGPoint(x: 250, y: 300)
        XCTAssertEqual(CanvasDropGeometry.zone(at: c, in: r), "center")
        XCTAssertEqual(CanvasDropGeometry.zone(at: CGPoint(x: 202, y: 300), in: r), "left")
        XCTAssertEqual(CanvasDropGeometry.zone(at: CGPoint(x: 298, y: 300), in: r), "right")
        XCTAssertEqual(CanvasDropGeometry.zone(at: CGPoint(x: 250, y: 252), in: r), "top")
        XCTAssertEqual(CanvasDropGeometry.zone(at: CGPoint(x: 250, y: 348), in: r), "bottom")
        XCTAssertNil(CanvasDropGeometry.zone(at: CGPoint(x: 10, y: 10), in: r))
        let rects = ["a": CGRect(x: 0, y: 0, width: 500, height: 600), "b": CGRect(x: 501, y: 0, width: 500, height: 600)]
        XCTAssertEqual(CanvasDropGeometry.hit(at: CGPoint(x: 751, y: 300), rects: rects)?.group, "b")
        XCTAssertEqual(CanvasDropGeometry.hit(at: CGPoint(x: 751, y: 300), rects: rects)?.zone, "center")
        XCTAssertNil(CanvasDropGeometry.hit(at: CGPoint(x: 2000, y: 300), rects: rects))
    }

    func testPreviewAndFit() {
        let r = CGRect(x: 100, y: 0, width: 400, height: 600)
        XCTAssertEqual(CanvasDropGeometry.preview(r, zone: "left"), CGRect(x: 100, y: 0, width: 200, height: 600))
        XCTAssertEqual(CanvasDropGeometry.preview(r, zone: "bottom"), CGRect(x: 100, y: 300, width: 400, height: 300))
        XCTAssertEqual(CanvasDropGeometry.preview(r, zone: "center"), r)
        XCTAssertFalse(CanvasDropGeometry.fits(r, zone: "left"))
        XCTAssertTrue(CanvasDropGeometry.fits(r, zone: "bottom"))
        XCTAssertTrue(CanvasDropGeometry.fits(r, zone: "center"))
    }

    func testMoveTabCenterMergesAndDropsEmptySource() {
        let m = model(groups: 2)
        let g0 = m.layout.groups[0].id, g1 = m.layout.groups[1].id
        let lone = m.layout.groups[1].tabs[0].id
        XCTAssertTrue(m.dropExternal(.tab(lone), onto: g0, zone: "center"))
        XCTAssertEqual(m.layout.groups.count, 1)
        XCTAssertEqual(m.layout.groups[0].tabs.count, 2)
        XCTAssertEqual(m.layout.groups[0].activeId, lone)
        XCTAssertEqual(m.layout.tree?.leaves, [g0])
        XCTAssertFalse(m.layout.groups.contains { $0.id == g1 })
    }

    func testMoveTabEdgeCreatesGroupAtEdge() {
        let m = model(groups: 2)
        let g0 = m.layout.groups[0].id, g1 = m.layout.groups[1].id
        m.layout.focus(group: g1)
        m.layout.openShell(title: "extra", cwd: "/p")
        let extra = m.layout.focusedTab!.id
        XCTAssertTrue(m.dropExternal(.tab(extra), onto: g0, zone: "left"))
        XCTAssertEqual(m.layout.groups.count, 3)
        let made = m.layout.focusedGroup!
        XCTAssertEqual(made.tabs.map(\.id), [extra])
        XCTAssertEqual(m.layout.tree?.box(made.id)?.x ?? 1, 0, accuracy: 0.0001)
        XCTAssertEqual(Set(m.layout.tree?.leaves ?? []), Set(m.layout.groups.map(\.id)))
        XCTAssertEqual(m.layout.groups.first { $0.id == g1 }?.tabs.count, 1)
    }

    func testMoveTabBottomAndRightPlacement() {
        let m = model(groups: 2)
        let g0 = m.layout.groups[0].id
        m.layout.focus(group: g0)
        m.layout.openShell(title: "extra", cwd: "/p")
        let extra = m.layout.focusedTab!.id
        XCTAssertTrue(m.dropExternal(.tab(extra), onto: g0, zone: "bottom"))
        let made = m.layout.focusedGroup!.id
        XCTAssertEqual(m.layout.tree?.neighbor(of: g0, .down), made)
    }

    func testMoveTabRejectsNoOps() {
        let m = model(groups: 1)
        let g = m.layout.groups[0].id
        let t = m.layout.groups[0].tabs[0].id
        XCTAssertFalse(m.dropExternal(.tab(t), onto: g, zone: "center"))
        XCTAssertFalse(m.dropExternal(.tab(t), onto: g, zone: "right"))
        m.layout.openShell(title: "x", cwd: "/p")
        XCTAssertFalse(m.dropExternal(.tab(t), onto: g, zone: "center"))
        XCTAssertFalse(m.dropExternal(.tab("missing"), onto: g, zone: "center"))
        XCTAssertFalse(m.dropExternal(.tab(t), onto: "missing", zone: "center"))
    }

    func testEdgeFallsBackToMergeAtMaxGroups() {
        let m = model(groups: WorkspaceLayout.defaultMax)
        let g0 = m.layout.groups[0].id
        m.layout.focus(group: g0)
        m.layout.openShell(title: "extra", cwd: "/p")
        let extra = m.layout.focusedTab!.id
        let other = m.layout.groups[1].id
        XCTAssertTrue(m.dropExternal(.tab(extra), onto: other, zone: "right"))
        XCTAssertEqual(m.layout.groups.count, WorkspaceLayout.defaultMax)
        XCTAssertTrue(m.layout.groups.first { $0.id == other }!.tabs.contains { $0.id == extra })
    }

    func testProjectAndFileDrops() {
        let m = model(groups: 2)
        let g0 = m.layout.groups[0].id
        XCTAssertTrue(m.dropExternal(.project("/work/z"), onto: g0, zone: "right"))
        XCTAssertEqual(m.layout.groups.count, 3)
        let tab = m.layout.focusedTab!
        XCTAssertEqual(tab.source, .shell)
        XCTAssertEqual(tab.cwd, "/work/z")

        XCTAssertTrue(m.dropExternal(.file("/a/b/c.swift"), onto: g0, zone: "center"))
        let files = m.layout.allTabs.filter { $0.source == .files }
        XCTAssertEqual(files.count, 1)
        XCTAssertEqual(files[0].cwd, "/a/b")
        XCTAssertEqual(m.layout.groups.first { $0.id == g0 }?.activeId, files[0].id)
        XCTAssertTrue(m.dropExternal(.file("/a/b/d.swift"), onto: g0, zone: "center"))
        XCTAssertEqual(m.layout.allTabs.filter { $0.source == .files }.count, 1)
        XCTAssertTrue(m.dropExternal(.file("/a/dir/"), onto: g0, zone: "center"))
        XCTAssertEqual(m.layout.allTabs.filter { $0.source == .files }.compactMap(\.cwd).sorted(), ["/a/b", "/a/dir"])
        XCTAssertFalse(m.dropExternal(.project("/x"), onto: "missing", zone: "center"))
    }

    func testCanDetach() {
        let m = model(groups: 2)
        let g = m.layout.groups[0].id
        XCTAssertFalse(m.layout.canDetach(group: g))
        m.layout.focus(group: g)
        m.layout.openShell(title: "x", cwd: "/p")
        XCTAssertTrue(m.layout.canDetach(group: g))
        let full = model(groups: WorkspaceLayout.defaultMax)
        full.layout.openShell(title: "x", cwd: "/p")
        XCTAssertFalse(full.layout.canDetach(group: full.layout.focusedGroup!.id))
    }

    func testFilesDragPayloadMatchesDropPrefix() {
        XCTAssertEqual(CanvasDropPayload.filePrefix, "ws.file:")
    }
}
