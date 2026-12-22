import XCTest
@testable import OrreryBridge
import OrreryUI
@testable import FeatureGit

@MainActor
final class WorktreeTests: XCTestCase {
    private nonisolated static func row(_ name: String, clean: Bool = true, eligible: Bool = true, reasons: [String] = [], merged: Bool = false) -> JSONValue {
        var o: [String: JSONValue] = [
            "root": .string("/r"), "path": .string("/r-wt/" + name), "branch": .string(name), "base": .string("main"),
            "clean": .bool(clean), "eligible": .bool(eligible), "reasons": .array(reasons.map { .string($0) }),
        ]
        if merged { o["mergedInto"] = .string("main") }
        return .object(o)
    }

    private nonisolated static func scan(_ rows: [JSONValue]) -> JSONValue {
        .object(["ok": .bool(true), "repos": .array([.object(["root": .string("/r"), "worktrees": .array(rows)])])])
    }

    private nonisolated static func standard(_ channel: String, _ req: JSONValue) -> JSONValue {
        switch (channel, req["op"]?.string) {
        case ("ccm:wt-sweep", "scan"):
            scan([
                row("done", merged: true),
                row("dirty", clean: false, eligible: false, reasons: ["dirty"]),
                row("ahead", eligible: false, reasons: ["notMerged"]),
                row("busy", merged: true),
            ])
        case ("ccm:wt-compare", _):
            .object(["ok": .bool(true), "base": .string("main"), "ahead": .number(req["branch"]?.string == "ahead" ? 2 : 0), "behind": .number(0), "files": .number(1), "merged": .bool(req["branch"]?.string != "ahead")])
        default: .object(["ok": .bool(true)])
        }
    }

    private func model(_ fake: RemoteFake) async -> WorktreeModel {
        let m = WorktreeModel(channels: fake, git: SampleGitSource())
        m.sessions = { [WorktreeSession(id: "t1", cwd: "/r-wt/busy/sub", title: "Fix", status: .working)] }
        m.setRepo("/r")
        await m.show()
        return m
    }

    func testDirtyUnmergedAndRunningAgentCannotBeRemoved() async {
        let fake = RemoteFake(Self.standard)
        let m = await model(fake)
        XCTAssertEqual(m.removable.map(\.name), ["done"])
        let rows = Dictionary(uniqueKeysWithValues: m.list.map { ($0.name, $0) })
        for name in ["dirty", "ahead", "busy"] { await m.remove(rows[name]!) }
        XCTAssertTrue(fake.requests("ccm:wt-sweep", op: "remove").isEmpty)
        XCTAssertEqual(m.blockers(rows["busy"]!), ["open"])
        XCTAssertTrue(m.canMerge(rows["ahead"]!))
        XCTAssertFalse(m.canMerge(rows["done"]!))
        let scan = fake.requests("ccm:wt-sweep", op: "scan").first
        XCTAssertEqual(scan?["busy"]?.array?.compactMap(\.string), ["/r-wt/busy/sub"])
        await m.sweep()
        XCTAssertEqual(fake.requests("ccm:wt-sweep", op: "remove").first?["paths"]?.array?.compactMap(\.string), ["/r-wt/done"])
    }

    func testUnsavedTextBlocksRemoveAndMerge() async {
        let fake = RemoteFake(Self.standard)
        let m = await model(fake)
        m.unsaved = { _ in true }
        await m.remove(m.list[0])
        await m.merge(m.list[2], mode: .ff)
        XCTAssertTrue(fake.requests("ccm:wt-sweep", op: "remove").isEmpty)
        XCTAssertTrue(fake.requests("ccm:wt-merge").isEmpty)
        XCTAssertEqual(m.note?.text, L.s("git.m2.unsaved"))
    }

    func testRefusedMergeAndCancelledMerge() async {
        let fake = RemoteFake(Self.standard)
        let m = await model(fake)
        fake.answerWith { c, r in c == "ccm:wt-merge" ? .object(["ok": .bool(false), "error": .string("not-ff")]) : Self.standard(c, r) }
        await m.merge(m.list[2], mode: .ff)
        XCTAssertEqual(m.note?.text, L.s("m3.wt.err.notFf"))
        XCTAssertNil(m.busy)
        XCTAssertEqual(fake.requests("ccm:wt-merge").first?["mode"]?.string, "ff")
        XCTAssertEqual(fake.requests("ccm:wt-merge").first?["dir"]?.string, "/r")
        fake.answerWith { c, r in c == "ccm:wt-merge" ? .object(["ok": .bool(false), "error": .string("cancelled")]) : Self.standard(c, r) }
        await m.merge(m.list[2], mode: .squash)
        XCTAssertNil(m.note)
    }

    func testLateScanForTheOldRepoIsDropped() async {
        let fake = RemoteFake(Self.standard)
        fake.hold { c, r in c == "ccm:wt-sweep" && r["roots"]?.array?.first?.string == "/old" }
        let m = WorktreeModel(channels: fake, git: SampleGitSource())
        m.setRepo("/old")
        let stale = Task { await m.scan(ask: false) }
        await waitFor { fake.held == 1 }
        m.setRepo("/r")
        fake.release(Self.scan([Self.row("old")]))
        await stale.value
        XCTAssertEqual(m.rows, .idle)
    }

    func testRemovalNoteNamesKeptBranchAndSkipReasons() {
        let note = WorktreeModel.removalNote(.object([
            "ok": .bool(true),
            "results": .array([.object(["path": .string("/a"), "removed": .bool(true), "branch": .string("kept")])]),
            "skipped": .array([.object(["path": .string("/b"), "reasons": .array([.string("recent")])])]),
        ]))
        XCTAssertEqual(note?.error, false)
        XCTAssertEqual(note?.text, [L.f("m3.wt.removed", 1), L.f("m3.wt.branchKept", 1), L.f("m3.wt.skipped", L.s("m3.wt.why.recent"))].joined(separator: " "))
    }
}
