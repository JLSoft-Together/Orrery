import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureDisk

private func entry(_ path: String, _ size: Double, dir: Bool) -> DiskEntry {
    DiskEntry(path: path, name: String(path.split(separator: "/").last ?? ""), size: size, dir: dir, mtime: 0, cloud: false, kind: nil)
}

private let rootReply = json(#"{"path":"/r","size":100,"total":100,"items":[{"path":"/r/a","name":"a","size":60,"dir":true},{"path":"/r/b","name":"b","size":40,"dir":false}]}"#)
private let kidReply = json(#"{"path":"/r/a","size":60,"total":60,"items":[{"path":"/r/a/x","name":"x","size":30,"dir":false},{"path":"/r/a/y","name":"y","size":20,"dir":false}]}"#)

@MainActor
final class SunburstTests: XCTestCase {
    private func until(_ done: () -> Bool) async {
        for _ in 0..<500 where !done() { try? await Task.sleep(for: .milliseconds(10)) }
        XCTAssertTrue(done())
    }

    func testRingsSplitInProportionAndNestInsideTheParent() {
        let items = Sunburst.build([entry("/r/a", 60, dir: true), entry("/r/b", 40, dir: false)], kids: ["/r/a": [entry("/r/a/x", 30, dir: false), entry("/r/a/y", 20, dir: false)]])
        XCTAssertEqual(items.map(\.entry.name), ["a", "x", "y", "b"])
        XCTAssertEqual(items.map(\.wedge.ring), [0, 1, 1, 0])
        XCTAssertEqual(items[0].wedge.span, 2 * .pi * 0.6, accuracy: 1e-9)
        XCTAssertEqual(items[3].wedge.a1, 2 * .pi, accuracy: 1e-9)
        XCTAssertGreaterThanOrEqual(items[1].wedge.a0, items[0].wedge.a0)
        XCTAssertLessThanOrEqual(items[2].wedge.a1, items[0].wedge.a1)
        XCTAssertEqual(items[1].share, 0.3, accuracy: 1e-9)
        XCTAssertTrue(Sunburst.build([], kids: [:]).isEmpty)
        XCTAssertTrue(Sunburst.build([entry("/z", 0, dir: false)], kids: [:]).isEmpty)
    }

    func testSliversAreDroppedAndChildrenNeverOverflow() {
        let parent = SunWedge(ring: 0, a0: 1, a1: 2)
        XCTAssertEqual(Sunburst.childRing(parent, parentSize: 100, sizes: [60, 30, 0.1]).count, 2)
        let over = Sunburst.childRing(parent, parentSize: 10, sizes: [60, 30])
        XCTAssertEqual(over.last?.wedge.a1 ?? 0, 2, accuracy: 1e-9)
    }

    func testHitMapsAPointToRingAndAngle() {
        let w = Sunburst.rootRing([1, 1]).map(\.wedge)
        let bounds = Sunburst.ringBounds(0, rings: 1)
        let r = (bounds.lo + bounds.hi) / 2
        XCTAssertEqual(Sunburst.hit(w, rings: 1, dx: r, dy: 0), 0)
        XCTAssertEqual(Sunburst.hit(w, rings: 1, dx: -r, dy: 0), 1)
        XCTAssertNil(Sunburst.hit(w, rings: 1, dx: 0, dy: 0))
        XCTAssertNil(Sunburst.hit(w, rings: 1, dx: 1.2, dy: 0))
    }

    private func model(_ hold: Set<String> = []) -> (DiskModel, GateChannels) {
        let gate = GateChannels(["ccm:diskmap-children": rootReply, "ccm:diskmap-delete": json(#"{"done":[{"path":"/r/a/x","size":30}],"failed":[],"freed":30,"permanent":false}"#)], hold: hold)
        return (DiskModel(hub: ChannelHub(channels: gate)), gate)
    }

    func testSwitchingToSunLoadsFolderChildrenOnceAndAllowsDeletingAnOuterItem() async {
        let (m, gate) = model()
        await m.open("/r")
        XCTAssertEqual(sent(gate.fake, "ccm:diskmap-children").count, 1)
        m.mode = .sun
        await until { m.sunExpanded == 1 }
        let asked = sent(gate.fake, "ccm:diskmap-children")
        XCTAssertEqual(asked.count, 2)
        XCTAssertEqual(asked.last?.first?["path"]?.string, "/r/a")
        XCTAssertEqual(asked.last?.first?["limit"]?.number, Double(Sunburst.kidsLimit))
        await m.loadSunKids()
        XCTAssertEqual(sent(gate.fake, "ccm:diskmap-children").count, 2)
    }

    func testOuterRingReplyForAnOldFolderIsDropped() async {
        let (m, gate) = model(["ccm:diskmap-children"])
        let first = Task { await m.open("/r") }
        await until { gate.pending == 1 }
        gate.release(0, rootReply)
        await first.value
        m.mode = .sun
        await until { gate.pending == 1 }
        let second = Task { await m.open("/other") }
        await until { gate.pending == 2 }
        gate.release(0, kidReply)
        gate.release(0, json(#"{"path":"/other","size":1,"total":1,"items":[{"path":"/other/f","name":"f","size":1,"dir":false}]}"#))
        await second.value
        XCTAssertEqual(m.sunExpanded, 0)
        XCTAssertEqual(m.sunItems.map(\.entry.path), ["/other/f"])
    }

    func testPickOpensFoldersAndCommandPickOnlySelects() async {
        let (m, _) = model()
        await m.open("/r")
        await m.sunPick(entry("/r/a", 60, dir: true), additive: true)
        XCTAssertEqual(m.selected, ["/r/a"])
        XCTAssertEqual(m.path, "/r")
        await m.sunPick(entry("/r/b", 40, dir: false), additive: false)
        XCTAssertEqual(m.selected, ["/r/a", "/r/b"])
        await m.sunPick(entry("/r/a", 60, dir: true), additive: false)
        XCTAssertEqual(m.path, "/r/a")
        XCTAssertTrue(m.selected.isEmpty)
    }

    func testRowLabelCarriesNameKindSizeAndRing() {
        let item = Sunburst.build([entry("/r/a", 60, dir: true)], kids: [:])[0]
        let label = SunburstView.rowLabel(item)
        XCTAssertTrue(label.contains("a"))
        XCTAssertTrue(label.contains("100%"))
        XCTAssertTrue(label.contains("1"))
    }
}
