import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureSettings

enum RecoveryFixtures {
    static let preview: JSONValue = .object([
        "ok": .bool(true), "token": .string("t1"), "file": .string("orrery-backup-demo.json"), "app": .string("5.0.0"),
        "platform": .string("darwin"), "createdAt": .string("2026-12-20T08:30:00.000Z"),
        "sections": .array([
            .object(["id": .string("appearance"), "count": .number(3), "missingPaths": .array([])]),
            .object(["id": .string("names"), "count": .number(2), "missingPaths": .array([.string("/home/demo/work/gone")])]),
            .object(["id": .string("run"), "count": .number(1), "missingPaths": .array([])]),
            .object(["id": .string("github"), "count": .number(1), "missingPaths": .array([])]),
            .object(["id": .string("bogus"), "count": .number(1), "missingPaths": .array([])]),
        ]),
        "github": .array([.string("demo-octo")]),
    ])

    static func failed(_ code: String) -> JSONValue { .object(["ok": .bool(false), "error": .string(code)]) }
}

@MainActor
func isolate(_ rig: SetupRig) {
    rig.model.doors.home = "/home/demo"
    rig.model.doors.dataDir = { "/home/demo/data" }
    rig.model.doors.readClipboard = { nil }
    rig.model.doors.reveal = { _ in XCTFail("no Finder in tests") }
    rig.model.doors.quit = { XCTFail("no quit in tests") }
}

@MainActor
final class RecoveryRestoreTests: XCTestCase {
    private func rig(_ extra: [String: JSONValue] = [:]) async -> SetupRig {
        let r = await SetupRig(["ccm:backup-pick": RecoveryFixtures.preview].merging(extra) { _, b in b }, page: .about)
        isolate(r)
        return r
    }

    func testBrokenFileChangesNothing() async {
        for (code, key) in [("invalid", "m11.restore.err.invalid"), ("too-large", "m11.restore.err.tooLarge"), ("read", "m11.restore.err.read")] {
            let r = await rig(["ccm:backup-pick": RecoveryFixtures.failed(code)])
            await r.model.restore.pick()
            XCTAssertEqual(r.model.restore.failure, key)
            XCTAssertNil(r.model.restore.preview)
            await r.model.restore.apply()
            XCTAssertTrue(r.ch.args("ccm:backup-apply").isEmpty)
        }
        let junk = await rig(["ccm:backup-pick": .object(["ok": .bool(true), "token": .string(""), "sections": .array([])])])
        await junk.model.restore.pick()
        XCTAssertEqual(junk.model.restore.failure, "m11.restore.err.invalid")
        XCTAssertNil(junk.model.restore.preview)
    }

    func testCancelledFilePickerIsSilent() async {
        let r = await rig(["ccm:backup-pick": RecoveryFixtures.failed("cancelled")])
        await r.model.restore.pick()
        XCTAssertNil(r.model.restore.failure)
        XCTAssertEqual(r.model.restore.phase, .idle)
    }

    func testPreviewSelectsOnlyWhatTheMacCanImport() async {
        let r = await rig()
        await r.model.restore.pick()
        let p = r.model.restore.preview
        XCTAssertEqual(p?.sections.map(\.id), ["appearance", "names", "run", "github"])
        XCTAssertEqual(r.model.restore.selected, ["appearance", "names", "run"])
        XCTAssertEqual(p?.when, "2026-12-20 08:30")
        r.model.restore.toggle("github")
        XCTAssertEqual(r.model.restore.selected, ["appearance", "names", "run"])
        r.model.restore.toggle("names")
        XCTAssertEqual(r.model.restore.selected, ["appearance", "run"])
    }

    func testDecliningTheConfirmChangesNothing() async {
        let r = await rig(["ccm:backup-apply": RecoveryFixtures.failed("cancelled")])
        await r.model.restore.pick()
        await r.model.restore.apply()
        XCTAssertEqual(r.ch.args("ccm:backup-apply"), [[.string("t1"), .array([.string("appearance"), .string("names"), .string("run")]), .string("orrery-backup-demo.json")]])
        XCTAssertEqual(r.model.restore.phase, .preview)
        XCTAssertNil(r.model.restore.failure)
        XCTAssertNil(r.model.restore.done)
    }

    func testSuccessWaitsForTheNextLaunch() async {
        let r = await rig(["ccm:backup-apply": .object(["ok": .bool(true), "local": .object(["ccm.theme": .string("galaxy")]), "github": .array([])])])
        await r.model.restore.pick()
        await r.model.restore.apply()
        XCTAssertEqual(r.model.restore.done, RestoreDone(sections: ["appearance", "names", "run"], settings: 1))
        XCTAssertNil(r.model.restore.preview)
        XCTAssertTrue(r.ch.args("ccm:backup-relaunch").isEmpty)
        XCTAssertEqual(r.model.backupsFolder, "/home/demo/data/backups")
    }

    func testFailuresSayWhetherAnythingChanged() async {
        for (code, key, keeps) in [("write", "m11.restore.err.write", true), ("expired", "m11.restore.err.expired", false), ("invalid", "m11.restore.err.invalid", false)] {
            let r = await rig(["ccm:backup-apply": RecoveryFixtures.failed(code)])
            await r.model.restore.pick()
            await r.model.restore.apply()
            XCTAssertEqual(r.model.restore.failure, key)
            XCTAssertEqual(r.model.restore.preview != nil, keeps)
            XCTAssertNil(r.model.restore.done)
        }
        let lost = await rig()
        await lost.model.restore.pick()
        await lost.model.restore.apply()
        XCTAssertEqual(lost.model.restore.failure, "m11.restore.err.unknownState")
        XCTAssertNil(lost.model.restore.done)
    }

    func testLatePreviewAfterLeavingIsDropped() async {
        let r = await rig()
        r.ch.hold("ccm:backup-pick")
        let task = Task { await r.model.restore.pick() }
        await r.until("pick held") { r.ch.pending("ccm:backup-pick") == 1 }
        r.model.page = .general
        r.ch.release("ccm:backup-pick", .success(RecoveryFixtures.preview))
        await task.value
        XCTAssertNil(r.model.restore.preview)
        XCTAssertEqual(r.model.restore.phase, .idle)
    }

    func testLateSuccessAfterLeavingIsStillReported() async {
        let r = await rig()
        await r.model.restore.pick()
        r.ch.hold("ccm:backup-apply")
        let task = Task { await r.model.restore.apply() }
        await r.until("apply held") { r.ch.pending("ccm:backup-apply") == 1 }
        r.model.page = .general
        r.model.restore.cancel()
        XCTAssertEqual(r.model.restore.phase, .applying)
        r.ch.release("ccm:backup-apply", .success(.object(["ok": .bool(true)])))
        await task.value
        XCTAssertNotNil(r.model.restore.done)
    }

    func testLeavingAndEscapeClosePreview() async {
        let r = await rig()
        await r.model.restore.pick()
        XCTAssertTrue(r.model.dropAsks())
        XCTAssertNil(r.model.restore.preview)
        await r.model.restore.pick()
        r.model.page = .general
        XCTAssertNil(r.model.restore.preview)
    }
}
