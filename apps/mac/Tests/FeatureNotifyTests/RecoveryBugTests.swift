import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureSettings

@MainActor
final class RecoveryBugTests: XCTestCase {
    private let items: JSONValue = .object(["ok": .bool(true), "limit": .number(1000), "items": .array([
        .object(["name": .string("report.txt"), "bytes": .number(600), "kind": .string("report")]),
        .object(["name": .string("logs/host.log"), "bytes": .number(700), "kind": .string("log")]),
        .object(["name": .string("dumps/x.dmp"), "bytes": .number(9000), "kind": .string("dump")]),
    ])])

    private func rig(_ extra: [String: JSONValue] = [:]) async -> SetupRig {
        let r = await SetupRig(["ccm:bug-report-preview": items].merging(extra) { _, b in b }, page: .about)
        isolate(r)
        return r
    }

    func testDetailsHideSecretsAndHome() {
        let token = "ghp_abcdefghijklmnopqrstuvwxyz0123456789"
        let text = BugDiagnostics.text(version: "5", build: "1", system: "macOS", locale: "vi", dataDir: "/home/demo/x/\(token)", home: "/home/demo")
        XCTAssertFalse(text.contains(token), text)
        XCTAssertFalse(text.contains("/home/demo"), text)
        XCTAssertTrue(text.contains("Data: ~/x/"), text)
    }

    func testPreviewListsFilesWithoutDumpsAndSaveSendsTheShownPage() async {
        let r = await rig(["ccm:bug-report-save": .object(["ok": .bool(true), "path": .string("/home/demo/Downloads/r.zip"), "files": .number(3), "cut": .array([.string("a")]), "skipped": .array([])])])
        r.model.openBugReport()
        await r.until("preview") { r.model.bug.preview != nil }
        let p = r.model.bug.preview
        XCTAssertEqual(p?.items.map(\.name), ["report.txt", "logs/host.log"])
        XCTAssertEqual(p?.over, true)
        let shown = r.model.bug.page
        XCTAssertTrue(shown.contains("Data: ~/data"), shown)
        await r.model.bug.save()
        XCTAssertEqual(r.ch.args("ccm:bug-report-save"), [[.object(["page": .string(shown), "errors": .string(""), "dumps": .bool(false)])]])
        XCTAssertEqual(r.model.bug.saved, BugSaved(path: "/home/demo/Downloads/r.zip", files: 3, cut: 1, skipped: 0))
        XCTAssertNil(r.model.bug.preview)
        XCTAssertTrue(r.ch.args("ccm:logs").isEmpty)
    }

    func testSaveCancelAndDiskError() async {
        for (code, key) in [("cancel", String?.none), ("io", "m11.bug.err.io")] {
            let r = await rig(["ccm:bug-report-save": .object(["ok": .bool(false), "code": .string(code)])])
            await r.model.bug.open(page: "p")
            await r.model.bug.save()
            XCTAssertEqual(r.model.bug.failure, key)
            XCTAssertNotNil(r.model.bug.preview)
            XCTAssertNil(r.model.bug.saved)
        }
    }

    func testCopyShowsExactlyWhatReachedTheClipboard() async {
        let r = await rig(["ccm:logs": .object(["ok": .bool(true)])])
        r.model.doors.readClipboard = { "Orrery 5\n## host.log\nline" }
        await r.model.bug.open(page: "p")
        r.model.copyBugReport()
        await r.until("copied") { r.model.bug.copied != nil }
        XCTAssertEqual(r.model.bug.copied, "Orrery 5\n## host.log\nline")
        XCTAssertEqual(r.ch.args("ccm:logs"), [[.string("copy"), .string("p")]])

        let bad = await rig(["ccm:logs": .object(["ok": .bool(false)])])
        await bad.model.bug.open(page: "p")
        await bad.model.bug.copy(read: { "old clipboard" })
        XCTAssertNil(bad.model.bug.copied)
        XCTAssertEqual(bad.model.bug.failure, "m11.bug.err.copy")
    }

    func testLateRepliesAfterLeavingAreDropped() async {
        let r = await rig()
        r.ch.hold("ccm:bug-report-preview")
        let opening = Task { await r.model.bug.open(page: "p") }
        await r.until("preview held") { r.ch.pending("ccm:bug-report-preview") == 1 }
        r.model.page = .general
        r.ch.release("ccm:bug-report-preview", .success(items))
        await opening.value
        XCTAssertNil(r.model.bug.preview)
        XCTAssertFalse(r.model.bug.loading)

        r.model.page = .about
        await r.model.bug.open(page: "p")
        r.ch.hold("ccm:bug-report-save")
        let saving = Task { await r.model.bug.save() }
        await r.until("save held") { r.ch.pending("ccm:bug-report-save") == 1 }
        r.model.bug.close()
        XCTAssertNotNil(r.model.bug.preview)
        r.model.page = .general
        r.ch.release("ccm:bug-report-save", .success(.object(["ok": .bool(true), "path": .string("/x")])))
        await saving.value
        XCTAssertNil(r.model.bug.saved)
        XCTAssertNil(r.model.bug.busy)
    }
}
