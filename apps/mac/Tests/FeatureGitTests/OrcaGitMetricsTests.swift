import XCTest
import SwiftUI
import OrreryBridge
import OrreryUI
@testable import FeatureGit

@MainActor
final class OrcaGitMetricsTests: XCTestCase {
    func testChangesRowMeasuresMatchOrca() {
        XCTAssertEqual(Dim.Changes.row, 24)
        XCTAssertEqual(Dim.Changes.dirText, 11)
        XCTAssertEqual(Dim.Changes.hover, 0.4)
        XCTAssertEqual(Dim.Changes.selected, 0.6)
    }

    func testRowFillScalesBaseAlpha() {
        let base = RGBA(0x808080, alpha: 0.1)
        XCTAssertEqual(ChangesRowStyle.fill(selected: false, hovering: false, base: base).a, 0)
        XCTAssertEqual(ChangesRowStyle.fill(selected: false, hovering: true, base: base).a, 0.04, accuracy: 1e-9)
        XCTAssertEqual(ChangesRowStyle.fill(selected: true, hovering: true, base: base).a, 0.06, accuracy: 1e-9)
    }

    func testRowSplitsNameAndDirAndCounts() {
        let s = ChangesRowStyle.split("src/rail/fold.rs")
        XCTAssertEqual(s.name, "fold.rs")
        XCTAssertEqual(s.dir, "src/rail")
        XCTAssertEqual(ChangesRowStyle.split("a.txt").dir, "")
        let c = ChangesRowStyle.counts(GitNumstat(added: 9, removed: 0))
        XCTAssertEqual(c.added, "+9")
        XCTAssertNil(c.removed)
        XCTAssertNil(ChangesRowStyle.counts(nil).added)
    }

    func testEveryKindHasIcon() {
        for k in GitChangeKind.allCases { _ = ChangesRowStyle.icon(k) }
        XCTAssertNotEqual(ChangesRowStyle.icon(.added), ChangesRowStyle.icon(.deleted))
    }

    func testNumstatParse() {
        let raw = "9\t3\tsrc/a.rs\0-\t-\tbin/x.png\0" + "2\t0\tdir with space/b.md\0"
        let m = GitParse.numstat(z: raw)
        XCTAssertEqual(m["src/a.rs"], GitNumstat(added: 9, removed: 3))
        XCTAssertEqual(m["bin/x.png"], GitNumstat(added: 0, removed: 0))
        XCTAssertEqual(m["dir with space/b.md"], GitNumstat(added: 2, removed: 0))
        XCTAssertEqual(m.count, 3)
    }

    func testModelLoadsNumstat() async {
        let m = ChangesModel(repo: "/w/orrery", git: SampleGitSource())
        await m.load()
        XCTAssertEqual(m.stats["src/rail/fold.rs"], GitNumstat(added: 9, removed: 3))
    }

    func testGraphUsesFiveOrcaColors() {
        XCTAssertEqual(Dim.GitLog.colors, 5)
        XCTAssertEqual(Dim.GitLane.light, [0xffb000, 0xdc267f, 0x994f00, 0x40b0a6, 0xb66dff])
        XCTAssertEqual(Dim.GitLane.dark[2], 0xce9178)
        XCTAssertEqual(Dim.GitLane.slot(7), 2)
        XCTAssertEqual(Dim.GitLane.slot(-1), 4)
        XCTAssertEqual(Dim.GitLane.hex(5, dark: false), 0xffb000)
    }

    func testLaneConstantsAndNodes() {
        XCTAssertEqual(GraphCellLayout.lane, 11)
        XCTAssertEqual(GraphCellLayout.dotRadius, 3.5)
        XCTAssertEqual(GraphCellLayout.stroke, 1.5)
        XCTAssertEqual(GraphNode.of(head: true, merge: true), .head)
        XCTAssertEqual(GraphNode.head.radius, 6.5)
        XCTAssertEqual(GraphNode.head.innerRadius, 1.5)
        XCTAssertEqual(GraphNode.merge.radius, 4.5)
        XCTAssertEqual(GraphNode.merge.innerRadius, 2)
        XCTAssertNil(GraphNode.plain.innerRadius)
    }

    func testCurveRadiusClampsToLaneAndHeight() {
        let top = GraphSegment(x0: 11, y0: 0, x1: 22, y1: 12, color: 0, top: true)
        XCTAssertEqual(top.radius, 11)
        let far = GraphSegment(x0: 11, y0: 12, x1: 55, y1: 24, color: 0, top: false)
        XCTAssertEqual(far.radius, 11)
        let tight = GraphSegment(x0: 11, y0: 0, x1: 22, y1: 4, color: 0, top: true)
        XCTAssertEqual(tight.radius, 4)
    }

    func testCurveCommandsMatchWinPath() {
        let top = GraphSegment(x0: 11, y0: 0, x1: 22, y1: 12, color: 0, top: true)
        XCTAssertEqual(top.commands, [.move(11, 0), .line(11, 1), .corner(CGPoint(x: 11, y: 12), to: CGPoint(x: 22, y: 12), radius: 11), .line(22, 12)])
        let bottom = GraphSegment(x0: 11, y0: 12, x1: 22, y1: 24, color: 0, top: false)
        XCTAssertEqual(bottom.commands, [.move(11, 12), .line(11, 12), .corner(CGPoint(x: 22, y: 12), to: CGPoint(x: 22, y: 24), radius: 11), .line(22, 24)])
        XCTAssertEqual(GraphSegment(x0: 11, y0: 0, x1: 11, y1: 12, color: 0, top: true).commands, [.move(11, 0), .line(11, 12)])
    }

    func testSegmentsMarkHalf() {
        let json = #"{"lane":0,"color":0,"width":2,"edges":[{"from":0,"to":1,"color":1,"half":"top"},{"from":0,"to":1,"color":1,"half":"bottom"}]}"#
        let row = try! JSONDecoder().decode(GitGraphRow.self, from: Data(json.utf8))
        let segs = GraphCellLayout.segments(row, height: 24)
        XCTAssertEqual(segs.map(\.top), [true, false])
    }
}
