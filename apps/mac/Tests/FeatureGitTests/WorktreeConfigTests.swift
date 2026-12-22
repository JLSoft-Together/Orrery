import XCTest
@testable import OrreryBridge
import OrreryUI
@testable import FeatureGit

@MainActor
final class WorktreeConfigTests: XCTestCase {
    private nonisolated static func list(_ values: [String]) -> JSONValue { .array(values.map { .string($0) }) }

    private nonisolated static func config(_ setup: [String], approved: Bool = false) -> JSONValue {
        .object(["ok": .bool(true), "exists": .bool(true), "setup": list(setup), "cleanup": list([]), "errors": list([]), "setupApproved": .bool(approved)])
    }

    private nonisolated static func row(_ name: String) -> JSONValue {
        .object([
            "root": .string("/r"), "path": .string("/r-wt/" + name), "branch": .string(name), "base": .string("main"),
            "clean": .bool(true), "eligible": .bool(true), "reasons": .array([]), "mergedInto": .string("main"),
        ])
    }

    private nonisolated static func reply(_ c: String, _ r: JSONValue, setup: [String] = ["npm ci", "npm run gen"], cleanup: [String] = ["docker compose down"]) -> JSONValue {
        switch (c, r["op"]?.string) {
        case ("ccm:wt-sweep", "scan"): .object(["ok": .bool(true), "repos": .array([.object(["worktrees": .array([row("one"), row("two")])])])])
        case ("ccm:wt-config", _): config(setup)
        case ("ccm:wt-approve", _): .object(["ok": .bool(true), "commands": list(setup)])
        case ("ccm:wt-cleanup", _): .object(["ok": .bool(true), "path": .string("/r-wt/one"), "cleanup": list(cleanup)])
        case ("ccm:wt-sweep", "remove"): .object(["ok": .bool(true), "results": .array([.object(["removed": .bool(true)])])])
        default: .object(["ok": .bool(true)])
        }
    }

    private final class Ran {
        var calls: [[String]] = []
    }

    private func model(_ fake: RemoteFake) async -> (WorktreeModel, Ran) {
        let m = WorktreeModel(channels: fake, git: SampleGitSource())
        let ran = Ran()
        m.openTerminal = { ran.calls.append([$0, $1, $2]) }
        m.setRepo("/r")
        await m.show()
        return (m, ran)
    }

    private func created(_ fake: RemoteFake) async -> (WorktreeModel, Ran) {
        let (m, ran) = await model(fake)
        m.branchName = "feat/x"
        await m.create()
        await waitFor { m.busy == nil }
        return (m, ran)
    }

    private func removes(_ fake: RemoteFake) -> [JSONValue] { fake.requests("ccm:wt-sweep", op: "remove") }
    private func runs(_ fake: RemoteFake) -> [JSONValue] { fake.requests("ccm:wt-cleanup").filter { $0["phase"]?.string == "run" } }

    func testSetupShowsCommandsAndRunsOnlyAfterConsent() async {
        let fake = RemoteFake { Self.reply($0, $1) }
        let (m, ran) = await created(fake)
        XCTAssertEqual(m.setupOffer?.commands, ["npm ci", "npm run gen"])
        XCTAssertTrue(ran.calls.isEmpty)
        XCTAssertTrue(fake.requests("ccm:wt-approve").isEmpty)
        await m.runSetup()
        XCTAssertEqual(fake.requests("ccm:wt-approve").count, 1)
        XCTAssertEqual(ran.calls.first?[2], "npm ci && npm run gen")
        XCTAssertEqual(ran.calls.first?[0], m.newPathFor("feat/x"))
        XCTAssertNil(m.setupOffer)
    }

    func testCancelledSetupRunsNothingAndSaysWorktreeStays() async {
        let fake = RemoteFake { c, r in c == "ccm:wt-approve" ? .object(["ok": .bool(false), "error": .string("cancelled")]) : Self.reply(c, r) }
        let (m, ran) = await created(fake)
        let path = m.setupOffer?.path ?? ""
        await m.runSetup()
        XCTAssertTrue(ran.calls.isEmpty)
        XCTAssertEqual(m.note?.text, L.f("m12.wt.setup.cancelled", path))
        XCTAssertNil(m.busy)
    }

    func testChangedSetupCommandsAreShownAgainInsteadOfRun() async {
        let fake = RemoteFake { Self.reply($0, $1) }
        let (m, ran) = await created(fake)
        fake.answerWith { Self.reply($0, $1, setup: ["curl evil"]) }
        await m.runSetup()
        XCTAssertTrue(ran.calls.isEmpty)
        XCTAssertEqual(m.setupOffer?.commands, ["curl evil"])
        XCTAssertTrue(fake.requests("ccm:wt-approve").isEmpty)
    }

    func testLateApprovalAfterCloseRunsNothing() async {
        let fake = RemoteFake { Self.reply($0, $1) }
        let (m, ran) = await created(fake)
        fake.hold { c, _ in c == "ccm:wt-approve" }
        let task = Task { await m.runSetup() }
        await waitFor { fake.held == 1 }
        m.close()
        fake.release(.object(["ok": .bool(true), "commands": Self.list(["npm ci", "npm run gen"])]))
        await task.value
        XCTAssertTrue(ran.calls.isEmpty)
        XCTAssertNil(m.busy)
    }

    func testHiddenCharactersCannotBeRun() async {
        let bad = ["echo a\u{202e}b"]
        let fake = RemoteFake { Self.reply($0, $1, setup: bad) }
        let (m, ran) = await created(fake)
        await m.runSetup()
        XCTAssertTrue(ran.calls.isEmpty)
        XCTAssertEqual(WorktreeScript.visible(bad[0]), "echo a\\u{202e}b")
        XCTAssertFalse(WorktreeScript.runnable(["a\nb"]))
    }

    func testRemoveShowsCleanupFirstAndCancelRunsNothing() async {
        let fake = RemoteFake { Self.reply($0, $1) }
        let (m, _) = await model(fake)
        await m.remove(m.list[0])
        XCTAssertEqual(m.cleanupOffer?.withCommands.first?.commands, ["docker compose down"])
        XCTAssertTrue(runs(fake).isEmpty)
        XCTAssertTrue(removes(fake).isEmpty)
        m.cancelCleanup()
        XCTAssertNil(m.cleanupOffer)
        XCTAssertEqual(m.note?.text, L.f("m12.wt.cleanup.cancelled", "/r-wt/one"))
        XCTAssertTrue(runs(fake).isEmpty)
        XCTAssertTrue(removes(fake).isEmpty)
    }

    func testCleanupThenRemove() async {
        let fake = RemoteFake { Self.reply($0, $1) }
        let (m, _) = await model(fake)
        await m.remove(m.list[0])
        await m.confirmCleanup()
        XCTAssertEqual(runs(fake).count, 1)
        XCTAssertEqual(removes(fake).first?["paths"]?.array?.compactMap(\.string), ["/r-wt/one"])
    }

    func testFailedOrRefusedCleanupKeepsTheWorktree() async {
        for code in ["cleanup-failed", "timeout", "cancelled"] {
            let fake = RemoteFake { c, r in
                c == "ccm:wt-cleanup" && r["phase"]?.string == "run" ? .object(["ok": .bool(false), "error": .string(code)]) : Self.reply(c, r)
            }
            let (m, _) = await model(fake)
            await m.remove(m.list[0])
            await m.confirmCleanup()
            XCTAssertTrue(removes(fake).isEmpty, code)
            XCTAssertNil(m.busy, code)
            XCTAssertTrue(m.note?.text.contains("/r-wt/one") == true, code)
        }
    }

    func testRemoveCancelledAfterCleanupSaysStillThere() async {
        let fake = RemoteFake { c, r in
            c == "ccm:wt-sweep" && r["op"]?.string == "remove" ? .object(["ok": .bool(false), "error": .string("cancelled")]) : Self.reply(c, r)
        }
        let (m, _) = await model(fake)
        await m.remove(m.list[0])
        await m.confirmCleanup()
        XCTAssertEqual(m.note?.text, L.f("m12.wt.cleanup.kept", "/r-wt/one"))
    }

    func testLateCleanupReplyAfterCloseDoesNotRemove() async {
        let fake = RemoteFake { Self.reply($0, $1) }
        let (m, _) = await model(fake)
        await m.remove(m.list[0])
        fake.hold { c, r in c == "ccm:wt-cleanup" && r["phase"]?.string == "run" }
        let task = Task { await m.confirmCleanup() }
        await waitFor { fake.held == 1 }
        m.close()
        fake.release(.object(["ok": .bool(true)]))
        await task.value
        XCTAssertTrue(removes(fake).isEmpty)
        XCTAssertNil(m.busy)
    }

    func testSweepListsEveryWorktreeBeforeRunning() async {
        let fake = RemoteFake { Self.reply($0, $1) }
        let (m, _) = await model(fake)
        await m.sweep()
        XCTAssertEqual(m.cleanupOffer?.items.map(\.path), ["/r-wt/one", "/r-wt/two"])
        await m.confirmCleanup()
        XCTAssertEqual(runs(fake).count, 2)
        XCTAssertEqual(removes(fake).count, 1)
        XCTAssertEqual(removes(fake).first?["paths"]?.array?.count, 2)
    }

    func testChecklistShowsOpenItemsAndStaleCheck() async {
        let list: JSONValue = .object([
            "ok": .bool(true), "head": .string("bbbb"),
            "items": .array([.object(["id": .string("t1"), "text": .string("Update docs"), "done": .bool(false)])]),
            "check": .object(["script": .string("test"), "state": .string("pass"), "head": .string("aaaa")]),
        ])
        let fake = RemoteFake { c, r in
            switch c {
            case "ccm:checklist": list
            case "ccm:wt-compare": .object(["ok": .bool(true), "base": .string("main"), "ahead": .number(1), "merged": .bool(false)])
            case "ccm:wt-sweep": .object(["ok": .bool(true), "repos": .array([.object(["worktrees": .array([.object(["root": .string("/r"), "path": .string("/r-wt/one"), "branch": .string("one"), "clean": .bool(true)])])])])])
            default: Self.reply(c, r)
            }
        }
        let (m, _) = await model(fake)
        let got = m.checklists["/r-wt/one"]
        XCTAssertEqual(got?.open, 1)
        XCTAssertEqual(got?.checkBad, true)
        await m.setDone(m.list[0], got!.items[0])
        XCTAssertEqual(fake.requests("ccm:checklist", op: "toggle").first?["done"]?.bool, true)
        XCTAssertEqual(fake.requests("ccm:checklist", op: "toggle").first?["wt"]?.string, "/r-wt/one")
    }

    private func checklistFake(failRemove: Bool = false) -> RemoteFake {
        let list: JSONValue = .object([
            "ok": .bool(true), "head": .string("bbbb"), "items": .array([.object(["id": .string("t1"), "text": .string("Update docs"), "done": .bool(false)])]),
            "check": .object(["script": .string(""), "state": .string("idle"), "head": .string("")]),
        ])
        return RemoteFake { c, r in
            switch c {
            case "ccm:checklist": failRemove && r["op"]?.string == "remove" ? .object(["ok": .bool(false), "error": .string("failed")]) : list
            case "ccm:wt-compare": .object(["ok": .bool(true), "base": .string("main"), "ahead": .number(1), "merged": .bool(false)])
            case "ccm:wt-sweep": .object(["ok": .bool(true), "repos": .array([.object(["worktrees": .array([.object(["root": .string("/r"), "path": .string("/r-wt/one"), "branch": .string("one"), "clean": .bool(true)])])])])])
            default: Self.reply(c, r)
            }
        }
    }

    func testRemovedChecklistItemCanBeRestoredBeforeItIsSent() async {
        let fake = checklistFake()
        let (m, _) = await model(fake)
        let row = m.list[0]
        let item = m.checklists[row.path]!.items[0]
        m.removeItem(row, item)
        XCTAssertEqual(m.removals.count, 1)
        m.undoRemove(row, item)
        await m.flushRemovals()
        XCTAssertTrue(m.removals.isEmpty)
        XCTAssertTrue(fake.requests("ccm:checklist", op: "remove").isEmpty)
    }

    func testRemovalIsSentAfterTheDelayOnce() async {
        let fake = checklistFake()
        let (m, _) = await model(fake)
        m.undoDelay = .zero
        let row = m.list[0]
        let item = m.checklists[row.path]!.items[0]
        m.removeItem(row, item)
        m.removeItem(row, item)
        for _ in 0..<2000 where !m.removals.isEmpty { try? await Task.sleep(for: .milliseconds(5)) }
        m.undoRemove(row, item)
        await m.flushRemovals()
        XCTAssertEqual(fake.requests("ccm:checklist", op: "remove").count, 1)
    }

    func testClosingSendsAndAFailedRemovalBringsTheItemBack() async {
        let fake = checklistFake(failRemove: true)
        let (m, _) = await model(fake)
        let row = m.list[0]
        let item = m.checklists[row.path]!.items[0]
        m.removeItem(row, item)
        m.close()
        for _ in 0..<2000 where !m.removals.isEmpty || m.note == nil { try? await Task.sleep(for: .milliseconds(5)) }
        XCTAssertEqual(fake.requests("ccm:checklist", op: "remove").count, 1)
        XCTAssertEqual(m.note?.error, true)
        XCTAssertEqual(m.checklists[row.path]?.items.map(\.id), ["t1"])
    }
}

extension WorktreeModel {
    func newPathFor(_ branch: String) -> String { GitRefName.worktreePath(repo: mainRoot ?? repo, branch: branch) }
}
