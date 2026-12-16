import XCTest
import OrreryBridge
@testable import FeatureWorkspace

final class WsTreeTests: XCTestCase {
    func testSplitMoveSwapRemove() {
        var t = WsTree.leaf("a")
        t = t.splitting("a", adding: "b", row: true).splitting("b", adding: "c", row: false)
        XCTAssertEqual(t.leaves, ["a", "b", "c"])
        let boxes = t.geom!.panes
        XCTAssertEqual(boxes.first { $0.key == "a" }?.w, 0.5)
        XCTAssertEqual(boxes.first { $0.key == "c" }?.h, 0.5)
        let moved = t.moving("a", onto: "c", edge: .right)
        XCTAssertEqual(Set(moved.leaves), ["a", "b", "c"])
        XCTAssertNotEqual(moved, t)
        let swapped = t.swapping("a", "c")
        XCTAssertEqual(swapped.leaves, ["c", "b", "a"])
        XCTAssertEqual(t.removing("b")?.leaves, ["a", "c"])
        XCTAssertNil(WsTree.leaf("a").removing("a"))
    }

    func testRatioClampSnapAndDividers() {
        let t = WsTree.leaf("a").splitting("a", adding: "b", row: true)
        let tight = t.setting(ratio: 0.01, at: "")
        XCTAssertEqual(tight.geom?.panes.first?.w ?? 0, 0.15, accuracy: 0.0001)
        XCTAssertEqual(t.geom?.dividers.count, 1)
        XCTAssertEqual(t.geom?.dividers.first?.row, true)
        XCTAssertEqual(WsSnap.snap(0.34, span: 1000), 1.0 / 3.0, accuracy: 0.0001)
        XCTAssertEqual(WsSnap.snap(0.4, span: 1000), 0.4, accuracy: 0.0001)
        XCTAssertEqual(WsSnap.label(0.5), "50 / 50")
        XCTAssertEqual(WsSnap.clamp(2), 0.85, accuracy: 0.0001)
    }

    func testPresets() {
        let keys = ["a", "b", "c", "d"]
        for p in WsPreset.allCases where p != .one {
            let t = WsTree.preset(p, keys: keys, focus: "c")
            XCTAssertEqual(Set(t?.leaves ?? []), Set(keys), "\(p)")
        }
        XCTAssertNil(WsTree.preset(.one, keys: keys, focus: nil))
        let main = WsTree.preset(.mainCol, keys: keys, focus: "c")!
        XCTAssertEqual(main.leaves.first, "c")
        XCTAssertEqual(main.box("c")?.w ?? 0, 0.6, accuracy: 0.0001)
        XCTAssertEqual(WsTree.preset(.grid2, keys: keys, focus: nil)?.geom?.panes.count, 4)
    }

    func testFramesAndRename() {
        let t = WsTree.leaf("a").splitting("a", adding: "b", row: true)
        let framed = t.settled(projects: ["a": "/x", "b": "/y"])
        XCTAssertEqual(framed.frames.count, 2)
        XCTAssertFalse(framed.presetAllowed)
        XCTAssertEqual(framed.geom?.frames.count, 2)
        let one = t.settled(projects: ["a": "/x", "b": "/x"])
        XCTAssertTrue(one.frames.isEmpty)
        let named = framed.setting(frame: "/x", name: "Hello", tone: 3, folded: false)
        XCTAssertEqual(named.frames.first { $0.project == "/x" }?.name, "Hello")
        XCTAssertEqual(named.frames.first { $0.project == "/x" }?.tone, 3)
        XCTAssertEqual(t.renaming(["a": "0", "b": "1"]).leaves, ["0", "1"])
        XCTAssertFalse(WsTree(json: "{}").isValid)
    }

    func testNeighbor() {
        let t = WsTree.leaf("a").splitting("a", adding: "b", row: true)
        XCTAssertEqual(t.neighbor(of: "a", .right), "b")
        XCTAssertNil(t.neighbor(of: "a", .left))
    }
}

final class CanvasGeometryTests: XCTestCase {
    func testPanesFillCanvasWithSeam() {
        let t = WsTree.leaf("a").splitting("a", adding: "b", row: true)
        let size = CGSize(width: 1000, height: 600)
        let l = CanvasGeometry.layout(tree: t, size: size, gap: 8)
        let a = l.panes["a"]!, b = l.panes["b"]!
        XCTAssertEqual(a.minX, 0)
        XCTAssertEqual(b.maxX, 1000)
        XCTAssertEqual(b.minX - a.maxX, 8, accuracy: 0.001)
        XCTAssertEqual(a.height, 600)
        XCTAssertEqual(l.dividers.count, 1)
        XCTAssertEqual(l.dividers[0].line.minX, 500, accuracy: 0.001)
        XCTAssertEqual(l.dividers[0].ratio(at: CGPoint(x: 250, y: 0)), 0.25, accuracy: 0.0001)
    }

    func testFrameChromeInset() {
        let t = WsTree.leaf("a").splitting("a", adding: "b", row: true).settled(projects: ["a": "/x", "b": "/y"])
        let l = CanvasGeometry.layout(tree: t, size: CGSize(width: 1000, height: 600), gap: 0)
        let a = l.panes["a"]!, fa = l.frames["/x"]!
        XCTAssertEqual(a.minY - fa.minY, CanvasGeometry.headHeight)
        XCTAssertEqual(a.minX - fa.minX, CanvasGeometry.framePad)
        XCTAssertEqual(fa.maxY - a.maxY, CanvasGeometry.framePad)
    }

    func testStageBoxes() {
        let two = CanvasGeometry.stage(keys: ["a", "b"], size: CGSize(width: 800, height: 400), gap: 0)
        XCTAssertEqual(two["a"]?.width, 400)
        XCTAssertEqual(two["b"]?.minX, 400)
        XCTAssertEqual(CanvasGeometry.stage(keys: ["a"], size: CGSize(width: 800, height: 400), gap: 0)["a"]?.width, 800)
        XCTAssertEqual(CanvasGeometry.dragLabelKey(zone: "center", edge: nil), "ws.drag.swap")
        XCTAssertEqual(CanvasGeometry.dragLabelKey(zone: "left", edge: "left"), "ws.drag.split.left")
    }
}

final class WsDragTests: XCTestCase {
    private func session(_ w: CGFloat = 500) -> WsDrag {
        let d = WsDrag()
        d.setGeom(canvas: CGSize(width: w * 2, height: 600), panes: [("a", CGRect(x: 0, y: 0, width: w, height: 600)), ("b", CGRect(x: w, y: 0, width: w, height: 600))])
        return d
    }

    func testThresholdThenDockLeftOfTarget() {
        let d = session()
        XCTAssertTrue(d.down(CGPoint(x: 50, y: 10), kind: .pane, key: "a"))
        XCTAssertFalse(d.moved(CGPoint(x: 52, y: 12), swap: false).dragging)
        let s = d.moved(CGPoint(x: 700, y: 300), swap: false)
        XCTAssertTrue(s.dragging)
        XCTAssertEqual(s.preview?.zone, "left")
        XCTAssertEqual(s.action?.kind, "dock")
        let drop = d.up()
        XCTAssertEqual(drop?.key, "b")
        XCTAssertEqual(drop?.edge, "left")
        XCTAssertEqual(drop?.sourceKey, "a")
    }

    func testSwapWithModifier() {
        let d = session()
        d.down(CGPoint(x: 50, y: 10), kind: .pane, key: "a")
        let s = d.moved(CGPoint(x: 700, y: 300), swap: true)
        XCTAssertEqual(s.action?.kind, "swap")
        XCTAssertEqual(s.preview?.zone, "center")
        XCTAssertNotNil(s.preview?.from)
    }

    func testTooNarrowBlocksDrop() {
        let d = session(300)
        d.down(CGPoint(x: 50, y: 10), kind: .pane, key: "a")
        let s = d.moved(CGPoint(x: 400, y: 300), swap: false)
        XCTAssertEqual(s.preview?.bad, true)
        XCTAssertNil(s.action)
        XCTAssertNil(d.up())
    }

    func testEscapeCancels() {
        let d = session()
        d.down(CGPoint(x: 50, y: 10), kind: .pane, key: "a")
        XCTAssertTrue(d.moved(CGPoint(x: 700, y: 300), swap: false).dragging)
        XCTAssertTrue(d.escape())
        XCTAssertNil(d.up())
    }

    func testDropOnSelfIgnoredAndCompassTiles() {
        let d = session()
        d.down(CGPoint(x: 50, y: 10), kind: .pane, key: "a")
        let s = d.moved(CGPoint(x: 250, y: 300), swap: false)
        XCTAssertNil(s.action)
        let tiles = WsCompass.tiles(CGRect(x: 500, y: 0, width: 500, height: 600))
        XCTAssertEqual(Set(tiles.map(\.zone)), ["top", "left", "center", "right", "bottom"])
        XCTAssertEqual(tiles.first { $0.zone == "center" }?.left ?? 0, 728, accuracy: 0.001)
        XCTAssertEqual(WsCompass.fit(width: 300, height: 600, zone: "left", min: 220).ok, false)
        XCTAssertEqual(WsCompass.fit(width: 300, height: 600, zone: "center", min: 220).ok, true)
    }
}

@MainActor
final class WorkspaceModelCanvasTests: XCTestCase {
    private func defaults() -> UserDefaults {
        let d = UserDefaults(suiteName: "ws.canvas.\(UUID().uuidString)")!
        return d
    }

    private func model(groups: Int, defaults: UserDefaults? = nil) -> WorkspaceModel {
        let m = WorkspaceModel(defaults: defaults ?? self.defaults())
        m.layout.openShell(title: "g0", cwd: "/p")
        for i in 1..<groups { m.layout.splitRight(title: "g\(i)", cwd: "/p") }
        return m
    }

    func testStageModesAndPersistence() {
        let d = defaults()
        let m = model(groups: 3, defaults: d)
        XCTAssertEqual(m.stageMode, .grid)
        XCTAssertEqual(m.shownGroupIds.count, 3)
        m.setSeg(.one)
        XCTAssertEqual(m.seg, .one)
        XCTAssertEqual(m.shownGroupIds, [m.layout.focusedGroupId!])
        m.setSeg(.two)
        XCTAssertEqual(m.shownGroupIds.count, 2)
        XCTAssertTrue(m.shownGroupIds.contains(m.layout.focusedGroupId!))
        let again = WorkspaceModel(defaults: d)
        XCTAssertEqual(again.stageMode, .stage)
        XCTAssertEqual(again.stageCount, 2)
        let single = model(groups: 1)
        single.setSeg(.two)
        XCTAssertEqual(single.stageMode, .grid)
    }

    func testStageFollowsFocus() {
        let m = model(groups: 3)
        m.setSeg(.one)
        let first = m.layout.groups[0].id
        m.layout.focus(group: first)
        XCTAssertEqual(m.shownGroupIds, [first])
    }

    func testDropMovesAndUndoRestores() {
        let m = model(groups: 2)
        let a = m.layout.groups[0].id, b = m.layout.groups[1].id
        let before = m.layout.tree
        m.applyDrop(WsDrop(sourceKind: "pane", sourceKey: a, kind: "swap", key: b, edge: nil, slot: 0))
        XCTAssertEqual(m.layout.tree?.leaves, [b, a])
        XCTAssertTrue(m.canUndoLayout)
        XCTAssertEqual(m.undo?.labelKey, "ws.undo.swapped")
        m.undoLayout()
        XCTAssertEqual(m.layout.tree, before)
        XCTAssertNil(m.undo)
    }

    func testUndoInvalidWhenPaneSetChanges() {
        let m = model(groups: 2)
        let a = m.layout.groups[0].id, b = m.layout.groups[1].id
        m.applyDrop(WsDrop(sourceKind: "pane", sourceKey: a, kind: "dock", key: b, edge: "bottom", slot: 0))
        XCTAssertTrue(m.canUndoLayout)
        m.layout.splitRight(title: "x", cwd: "/p")
        XCTAssertFalse(m.canUndoLayout)
    }

    func testPresetBlockReasons() {
        let m = model(groups: 1)
        XCTAssertEqual(m.presetBlock(canvas: CGSize(width: 1000, height: 600)), .single)
        let two = model(groups: 3)
        XCTAssertNil(two.presetBlock(canvas: CGSize(width: 1200, height: 700)))
        XCTAssertEqual(two.presetBlock(canvas: CGSize(width: 300, height: 200)), .tooSmall)
        let framed = WorkspaceModel(defaults: defaults())
        framed.layout.openShell(title: "a", cwd: "/x")
        framed.layout.splitRight(title: "b", cwd: "/y")
        XCTAssertEqual(framed.presetBlock(canvas: CGSize(width: 1200, height: 700)), .frames)
        XCTAssertTrue(framed.layout.hasFrames)
    }

    func testApplyPresetAndEven() {
        let m = model(groups: 4)
        m.applyPreset(.grid2)
        XCTAssertEqual(m.layout.tree?.geom?.panes.count, 4)
        XCTAssertEqual(m.undo?.labelKey, "ws.undo.preset")
        m.layout.setRatio(0.3, at: "")
        m.evenLayout()
        XCTAssertEqual(m.layout.tree?.geom?.dividers.first?.ratio ?? 0, 0.5, accuracy: 0.0001)
        m.applyPreset(.one)
        XCTAssertEqual(m.seg, .one)
    }

    func testSavedLayoutKeepsTree() {
        var l = WorkspaceLayout()
        l.openShell(title: "a", cwd: "/p")
        l.splitRight(title: "b", cwd: "/p")
        l.splitRight(title: "c", cwd: "/p", row: false)
        l.setRatio(0.3, at: "")
        let snap = l.snapshot(name: "n")
        XCTAssertNotNil(snap.tree)
        var o = WorkspaceLayout()
        o.restore(snap) { _ in true }
        XCTAssertEqual(o.groups.count, 3)
        XCTAssertEqual(o.tree?.geom?.dividers.first?.ratio ?? 0, 0.3, accuracy: 0.0001)
        XCTAssertEqual(Set(o.tree?.leaves ?? []), Set(o.groups.map(\.id)))
        let legacy = SavedLayout(name: "old", savedAt: Date(), groups: snap.groups.map { SavedGroup(weight: 1, activeIndex: 0, tabs: $0.tabs) })
        var p = WorkspaceLayout()
        p.restore(legacy) { _ in true }
        XCTAssertEqual(p.tree?.geom?.panes.count, 3)
        XCTAssertEqual(p.tree?.geom?.panes.first?.w ?? 0, 1.0 / 3.0, accuracy: 0.0001)
    }

    func testMoveGroupAndNeighbors() {
        var l = WorkspaceLayout()
        l.openShell(title: "a", cwd: "/p")
        l.splitRight(title: "b", cwd: "/p")
        let a = l.groups[0].id, b = l.groups[1].id
        l.focus(group: a)
        l.focusNeighbor(.right)
        XCTAssertEqual(l.focusedGroupId, b)
        XCTAssertTrue(l.swapNeighbor(.left))
        XCTAssertEqual(l.groups.map(\.id), [b, a])
        XCTAssertTrue(l.moveGroup(b, onto: a, edge: .bottom))
        XCTAssertEqual(l.tree?.geom?.panes.first { $0.key == b }?.y, 0.5)
        XCTAssertFalse(l.moveGroup(a, onto: a, edge: .left))
    }
}
