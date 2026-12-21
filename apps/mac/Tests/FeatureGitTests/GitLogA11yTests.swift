import XCTest
@testable import OrreryBridge
import OrreryUI
@testable import FeatureGit

final class GitLogA11yTests: XCTestCase {
    private func node(_ build: (inout LogRefNode) -> Void) -> LogRefNode {
        var n = LogRefNode(id: "r:refs/heads/main", kind: .ref, title: "main", ref: "refs/heads/main", name: "main", refKind: "local")
        build(&n)
        return n
    }

    func testPlainBranchReadsTitleOnly() {
        XCTAssertEqual(node { _ in }.a11yLabel(title: "main"), "main")
    }

    func testStateWordsComeFromTextNotColor() {
        let n = node { $0.current = true; $0.tracked = true; $0.ahead = 1; $0.behind = 2; $0.favorite = true }
        let label = n.a11yLabel(title: "main", picked: true)
        for part in [L.s("log.refs.current"), L.s("log.refs.favoriteMark"), L.s("log.refs.tracked"), L.f("log.refs.ahead", 1), L.f("log.refs.behind", 2), L.s("log.refs.picked")] {
            XCTAssertTrue(label.contains(part), part)
        }
        XCTAssertTrue(label.hasPrefix("main"))
    }

    func testGoneAndTagAreSpoken() {
        XCTAssertTrue(node { $0.gone = true }.a11yLabel(title: "x").contains(L.s("log.refs.gone")))
        XCTAssertTrue(node { $0.refKind = "tag" }.a11yLabel(title: "v1").contains(L.s("log.refs.tag")))
    }

    func testSectionsKeepTheirTitle() {
        let s = LogRefNode(id: "local", kind: .section, title: "local")
        XCTAssertEqual(s.a11yLabel(title: "Local"), "Local")
    }

    func testNewKeysAreTranslated() {
        for k in ["log.refs.picked", "usage.chart.hint"] { XCTAssertNotEqual(L.s(k), k, k) }
    }
}
