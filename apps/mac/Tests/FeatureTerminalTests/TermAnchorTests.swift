import XCTest
import OrreryBridge
@testable import FeatureTerminal

final class TermAnchorTests: XCTestCase {
    let tools = TermAnchorTools(
        hash: { UInt64($0.trimmingCharacters(in: .whitespaces).utf8.reduce(7) { $0 &* 31 &+ UInt64($1) }) | 1 },
        relocate: { hash, old, first, hashes in
            for d in 0...5 {
                for a in d == 0 ? [old] : [old - d, old + d] {
                    let i = a - first
                    if i >= 0, i < hashes.count, hashes[i] == hash { return a }
                }
            }
            return nil
        }
    )

    func h(_ s: String) -> UInt64 { tools.hash(s) }

    func testSameRowStays() {
        let rows = [10: "$ make", 11: "ok"]
        XCTAssertEqual(TermAnchor.resolve(hash: h("$ make"), abs: 10, text: { rows[$0] }, tools: tools), .at(10))
    }

    func testRowDriftedWithinRadiusIsRelocated() {
        let rows = [10: "x", 11: "y", 12: "z", 13: "$ make", 14: "w"]
        XCTAssertEqual(TermAnchor.resolve(hash: h("$ make"), abs: 10, text: { rows[$0] }, tools: tools), .at(13))
    }

    func testMissingRowWithinRadiusIsDrifted() {
        let rows = [10: "x", 11: "y", 12: "z", 20: "$ make"]
        XCTAssertEqual(TermAnchor.resolve(hash: h("$ make"), abs: 10, text: { rows[$0] }, tools: tools), .drifted)
    }

    func testUnknownHashTrustsOriginalRow() {
        XCTAssertEqual(TermAnchor.resolve(hash: 0, abs: 4, text: { _ in "anything" }, tools: tools), .at(4))
    }

    func testNoRowsAvailableTrustsOriginalRow() {
        XCTAssertEqual(TermAnchor.resolve(hash: h("a"), abs: 4, text: { _ in nil }, tools: tools), .at(4))
    }

    func testPlaceDimsDriftedMarkAtOriginalRow() {
        let rows = [10: "x", 11: "y"]
        let mark = TermGutterMark(abs: 10, kind: .bookmark, hash: h("gone"))
        let placed = TermAnchor.place(mark, rows: rows, tools: tools)
        XCTAssertEqual(placed.abs, 10)
        XCTAssertTrue(placed.drifted)
        let ok = TermAnchor.place(TermGutterMark(abs: 10, kind: .ok, hash: h("y")), rows: rows, tools: tools)
        XCTAssertEqual(ok.abs, 11)
        XCTAssertFalse(ok.drifted)
    }

    func testJumpLinesDropDriftedAndMoveRelocated() {
        let rows = [20: "a", 21: "b", 22: "c", 23: "keep"]
        let lines = TermAnchor.lines(
            [(line: 20, hash: h("keep")), (line: 21, hash: h("lost")), (line: 22, hash: 0), (line: -1, hash: h("a"))],
            rows: { r in rows.filter { r.contains($0.key) } },
            tools: tools
        )
        XCTAssertEqual(lines, [23, 22])
    }

    func testCacheReusesResultUntilKeyChanges() {
        var cache = TermAnchorCache()
        var computed = 0
        let compute: () -> [TermPlacement?] = {
            computed += 1
            return [TermPlacement(abs: computed, drifted: false)]
        }
        let k = TermAnchorKey(revision: 1, topAbs: 10, rows: 24, liveTop: 100)
        let first = cache.resolve(k, compute: compute)
        XCTAssertEqual(cache.resolve(k, compute: compute), first)
        XCTAssertEqual(computed, 1)
        _ = cache.resolve(TermAnchorKey(revision: 1, topAbs: 11, rows: 24, liveTop: 100), compute: compute)
        _ = cache.resolve(TermAnchorKey(revision: 2, topAbs: 11, rows: 24, liveTop: 100), compute: compute)
        _ = cache.resolve(TermAnchorKey(revision: 2, topAbs: 11, rows: 24, liveTop: 101), compute: compute)
        XCTAssertEqual(computed, 4)
        cache.invalidate()
        _ = cache.resolve(TermAnchorKey(revision: 2, topAbs: 11, rows: 24, liveTop: 101), compute: compute)
        XCTAssertEqual(computed, 5)
    }

    func testLinesTakeOneSnapshotForAllItems() {
        let rows = [20: "a", 21: "b", 22: "c", 23: "keep", 40: "far"]
        var calls = 0
        let lines = TermAnchor.lines(
            [(line: 20, hash: h("keep")), (line: 40, hash: h("far")), (line: 22, hash: h("c"))],
            rows: { r in
                calls += 1
                return rows.filter { r.contains($0.key) }
            },
            tools: tools
        )
        XCTAssertEqual(calls, 1)
        XCTAssertEqual(lines, [23, 40, 22])
    }

    func testMissedCommandFallsBackToItsLineButBookmarkDoesNot() {
        let rows = [20: "omega"]
        let items = [(line: 20, hash: h("alpha"))]
        let lines = TermAnchor.lines(items, keepMissed: { _, _ in true }, rows: { r in rows.filter { r.contains($0.key) } }, tools: tools)
        XCTAssertEqual(lines, [20])
        XCTAssertEqual(TermAnchor.lines(items, rows: { r in rows.filter { r.contains($0.key) } }, tools: tools), [])
    }

    func testGutterMarksCarryHash() {
        var delta = HubMarks()
        delta.finished = [HubCommand(id: 1, trusted: true, command: "ls", exitCode: 0, elapsedMs: 1, endedAt: 1, line: 3, hash: 99)]
        delta.bookmarks = [HubBookmark(id: 2, kind: "manual", line: 4, detail: "", hash: 77)]
        var m = ShellMarks()
        m.apply(delta)
        XCTAssertEqual(TermGutter.marks(m).map(\.hash).sorted(), [77, 99])
    }
}
