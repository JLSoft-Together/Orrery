import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureSettings

@MainActor
final class RecoveryAccessSetupTests: XCTestCase {
    private func rig(_ page: SettingsPage, _ extra: [String: JSONValue] = [:]) async -> SetupRig {
        let r = await SetupRig(extra, page: page)
        isolate(r)
        return r
    }

    private func full(_ r: SetupRig) -> Bool? { r.model.channels.value(FileAccessModel.channel)?.bool }

    func testFullAccessFollowsTheReplyAndAsksOnlyOnce() async {
        let r = await rig(.about)
        XCTAssertEqual(r.ch.args("ccm:full-access"), [[.null]])
        r.ch.fake.set("ccm:full-access", .bool(true))
        await r.model.access.setFull(true)
        XCTAssertEqual(full(r), true)
        XCTAssertFalse(r.model.access.asking)
        XCTAssertNil(r.model.remote.asking)

        r.ch.fake.set("ccm:full-access", .bool(false))
        await r.model.access.setFull(true)
        XCTAssertEqual(full(r), false)
        XCTAssertNil(r.model.access.note)

        r.ch.fake.fail("ccm:full-access", .offline)
        await r.model.access.setFull(true)
        XCTAssertEqual(r.model.access.note, .failed)
        XCTAssertEqual(full(r), false)
    }

    func testForgetNeedsOneConfirm() async {
        let r = await rig(.about, ["ccm:forget-grants": .bool(true)])
        r.model.access.askForget()
        XCTAssertTrue(r.model.dropAsks())
        await r.model.access.forget()
        XCTAssertTrue(r.ch.args("ccm:forget-grants").isEmpty)
        r.model.access.askForget()
        await r.model.access.forget()
        XCTAssertEqual(r.model.access.note, .forgotten)
        XCTAssertEqual(r.ch.args("ccm:forget-grants"), [[]])
    }

    func testGrantAndLateReply() async {
        let r = await rig(.about, ["ccm:grant-folder": .string("/home/demo/work")])
        await r.model.access.grant()
        XCTAssertEqual(r.model.access.note, .granted("/home/demo/work"))
        XCTAssertEqual(r.model.shortPath("/home/demo/work"), "~/work")
        XCTAssertEqual(r.model.shortPath("/home/demolition"), "/home/demolition")
        r.ch.hold("ccm:grant-folder")
        let task = Task { await r.model.access.grant() }
        await r.until("grant held") { r.ch.pending("ccm:grant-folder") == 1 }
        r.model.page = .general
        r.ch.release("ccm:grant-folder", .success(.string("/home/demo/late")))
        await task.value
        XCTAssertNil(r.model.access.note)
        XCTAssertFalse(r.model.access.busy)
    }

    func testOwnStatusLineCanBeChainedAndStateIsReloaded() async {
        let r = await rig(.agents, ["ccm:statusline-state": .string("other"), "ccm:hooks-state": .string("partial")])
        XCTAssertEqual(r.model.bridge.state(.statusLine), .other)
        XCTAssertEqual(r.model.bridge.pending, [.statusLine, .hooks])
        XCTAssertTrue(r.ch.args("ccm:statusline-enable").isEmpty)
        XCTAssertTrue(r.ch.args("ccm:hooks-set").isEmpty)
        r.ch.fake.set("ccm:statusline-enable", .string("ok"))
        r.ch.fake.set("ccm:statusline-state", .string("ours"))
        await r.model.bridge.enable(.statusLine)
        XCTAssertEqual(r.model.bridge.state(.statusLine), .on)
        XCTAssertNil(r.model.bridge.failure)
        r.ch.fake.set("ccm:hooks-set", .string("cancelled"))
        await r.model.bridge.enable(.hooks)
        XCTAssertNil(r.model.bridge.failure)
        XCTAssertEqual(r.model.bridge.state(.hooks), .partial)
        await r.model.bridge.disableHooks()
        XCTAssertEqual(r.ch.args("ccm:hooks-set"), [[.bool(true)], [.bool(false)]])
    }

    func testBridgeErrorsAndUnreadableSettings() async {
        let r = await rig(.agents, ["ccm:statusline-state": .string("unreadable"), "ccm:hooks-set": .string("unreadable")])
        XCTAssertFalse(r.model.bridge.state(.statusLine).canEnable)
        await r.model.bridge.enable(.hooks)
        XCTAssertEqual(r.model.bridge.failure, "m11.setup.err.unreadable")
        r.ch.fake.set("ccm:hooks-set", .string("failed"))
        await r.model.bridge.enable(.hooks)
        XCTAssertEqual(r.model.bridge.failure, "m11.setup.err.failed")

        r.ch.hold("ccm:hooks-set")
        let task = Task { await r.model.bridge.enable(.hooks) }
        await r.until("set held") { r.ch.pending("ccm:hooks-set") == 1 }
        r.model.page = .general
        r.ch.release("ccm:hooks-set", .success(.string("failed")))
        await task.value
        XCTAssertNil(r.model.bridge.failure)
        XCTAssertNil(r.model.bridge.busy)
    }

    func testFirstRunOffersSetupOnce() async {
        let r = await rig(.general, ["ccm:hooks-state": .string("none")])
        let old = await r.model.offerSetup(fresh: false)
        XCTAssertFalse(old)
        XCTAssertNil(r.model.dialog)
        let first = await r.model.offerSetup(fresh: true)
        XCTAssertTrue(first)
        XCTAssertEqual(r.model.dialog, .setup)
        XCTAssertTrue(r.ch.args("ccm:hooks-set").isEmpty)
        r.model.closeDialog()
        let again = await r.model.offerSetup(fresh: true)
        XCTAssertFalse(again)

        let done = await rig(.general, ["ccm:statusline-state": .string("ours"), "ccm:hooks-state": .string("ours")])
        let nothing = await done.model.offerSetup(fresh: true)
        XCTAssertFalse(nothing)
        XCTAssertNil(done.model.dialog)
    }
}
