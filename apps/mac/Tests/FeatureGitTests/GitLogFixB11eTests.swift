import XCTest
import AppKit
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureGit

@MainActor
final class GitLogFixB11eTests: XCTestCase {
    private func model() -> GitLogModel {
        let m = GitLogModel(repo: "/w/orrery", defaults: UserDefaults(suiteName: "gitlog-b11e-\(UUID().uuidString)")!)
        m.snap = GitLogSnapshot(
            root: "/w/orrery", filters: GitLogFilters(), more: false, loading: false, loadingMore: false, selected: nil, detail: nil, detailLoading: false,
            mode: "graph", authors: [], head: GitLogHead(branch: "main", hash: "abc"), remotes: [],
            refs: GitLogRefs(local: [GitLogRef(ref: "refs/heads/main", name: "main"), GitLogRef(ref: "refs/heads/side", name: "side")], remotes: [], tags: [], me: nil), count: 0, lanes: 1
        )
        return m
    }

    func testNodesAreCachedUntilInputsChange() {
        let m = model()
        let refs = m.refsModel
        _ = refs.nodes
        _ = refs.nodes
        _ = refs.nodes
        XCTAssertEqual(refs.nodeBuilds, 1)
        refs.filter = "sid"
        XCTAssertEqual(refs.nodes.count, refs.nodes.count)
        XCTAssertEqual(refs.nodeBuilds, 2)
        refs.setGroup(false)
        _ = refs.nodes
        XCTAssertEqual(refs.nodeBuilds, 3)
        m.snap.refs?.local.append(GitLogRef(ref: "refs/heads/x", name: "x"))
        _ = refs.nodes
        XCTAssertEqual(refs.nodeBuilds, 4)
    }

    func testNewBranchDoesNotSwitchByDefault() {
        XCTAssertFalse(LogNewBranch(base: "HEAD", baseLabel: "HEAD").checkout)
    }

    func testRejectedDetailIsMasked() {
        let text = GitLogRefsModel.message(.rejected("token=abc123 failed"), name: "x", mask: { $0.replacingOccurrences(of: "abc123", with: "****") })
        XCTAssertTrue(text.contains("token=****"))
        XCTAssertFalse(text.contains("abc123"))
    }

    private func keyWindow(first: NSView) throws -> (NSWindow, NSView) {
        let w = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 300, height: 200), styleMask: [.titled], backing: .buffered, defer: false)
        let scope = NSView(frame: NSRect(x: 0, y: 0, width: 300, height: 200))
        w.contentView = scope
        first.frame = NSRect(x: 10, y: 10, width: 100, height: 40)
        scope.addSubview(first)
        w.makeKeyAndOrderFront(nil)
        try XCTSkipUnless(w.isKeyWindow, "no key window in this environment")
        XCTAssertTrue(w.makeFirstResponder(first))
        return (w, scope)
    }

    func testKeysIgnoredWhenTerminalOrHiddenViewHoldsFocus() throws {
        let plain = FocusableView()
        let (w1, scope1) = try keyWindow(first: plain)
        XCTAssertNotNil(LogKey.context(window: w1, scope: scope1, diffOpen: true, diffFull: false))
        plain.isHidden = true
        XCTAssertNil(LogKey.context(window: w1, scope: scope1, diffOpen: true, diffFull: false))
        w1.orderOut(nil)

        let reserved = ReservedFocusable()
        let (w2, scope2) = try keyWindow(first: reserved)
        XCTAssertNil(LogKey.context(window: w2, scope: scope2, diffOpen: true, diffFull: false))
        w2.orderOut(nil)
    }
}

private class FocusableView: NSView {
    override var acceptsFirstResponder: Bool { true }
}

private final class ReservedFocusable: FocusableView, KeyReserving {}
