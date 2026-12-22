import XCTest
import OrreryBridge
@testable import FeatureSettings

@MainActor
final class SetupPhoneExtraTests: XCTestCase {
    private let setup = "ccm:remote-push-setup"
    private let remove = "ccm:remote-push-remove"
    private let install = "ccm:remote-install"
    private let clip = "ccm:remote-relay-clipboard"
    private let deploy = "ccm:remote-relay-deploy"

    private func apk(source: String = "release", running: Bool = true) -> JSONValue {
        .object([
            "ok": .bool(true), "apk": .object(["name": .string("remote.apk"), "size": .number(2_097_152)]),
            "source": .string(source), "version": .string("1.2.0"), "running": .bool(running),
        ])
    }

    private var started: JSONValue {
        .object(["ok": .bool(true), "page": .string("/app/i/tok"), "port": .number(8123), "exp": .number(4_000_000_000), "addresses": .array([.string("10.0.0.2"), .string("fe80::1")])])
    }

    private func rig(_ extra: [String: JSONValue] = [:]) async -> SetupRig {
        let base: [String: JSONValue] = [setup: okReply, remove: okReply, install: apk()]
        return await SetupRig(base.merging(extra) { _, b in b }, page: .connect)
    }

    private func ops(_ r: SetupRig) -> [String] { r.ch.args(install).compactMap { $0.first?["op"]?.string } }

    func testPushFilesArePickedAndOnlyTheirPathsAreSent() async {
        let r = await rig()
        var prompts: [String] = []
        r.model.doors.pickFile = { prompt, done in
            prompts.append(prompt)
            done(prompts.count == 1 ? "/tmp/fake/google-services.json" : "/tmp/fake/account.json")
        }
        r.model.pickPushFiles()
        await r.until("setup sent") { !r.ch.args(self.setup).isEmpty && r.model.remote.desk.idle }
        XCTAssertEqual(prompts.count, 2)
        XCTAssertEqual(r.ch.args(setup), [[.object(["googleServicesPath": .string("/tmp/fake/google-services.json"), "serviceAccountPath": .string("/tmp/fake/account.json")])]])
    }

    func testCancelledSecondPickSendsNothing() async {
        let r = await rig()
        var picks = 0
        r.model.doors.pickFile = { _, done in
            picks += 1
            done(picks == 1 ? "/tmp/fake/google-services.json" : nil)
        }
        r.model.pickPushFiles()
        XCTAssertEqual(picks, 2)
        XCTAssertTrue(r.ch.args(setup).isEmpty)
    }

    func testBadFirebaseFileShowsItsOwnNote() async {
        let r = await rig([setup: failReply("mismatch_project")])
        await r.model.remote.setupPush(PushFiles(googleServices: "/a", serviceAccount: "/b"))
        XCTAssertEqual(r.model.remote.desk.note?.key, "m4b.err.mismatch_project")
    }

    func testRemovingPushAsksOnceFirst() async {
        let r = await rig()
        r.model.remote.ask(.removePush)
        XCTAssertTrue(r.ch.args(remove).isEmpty)
        await r.model.remote.confirm()
        XCTAssertEqual(r.ch.args(remove).count, 1)
    }

    func testDownloadLinksFollowStartAndLeaveStopsThem() async {
        let r = await rig()
        r.ch.fake.set(install, started)
        await r.model.remote.startInstall()
        XCTAssertEqual(r.model.remote.installLive?.links, ["http://10.0.0.2:8123/app/i/tok", "http://[fe80::1]:8123/app/i/tok"])
        r.model.remote.leave()
        XCTAssertNil(r.model.remote.installLive)
        await r.until("stopped") { self.ops(r).contains("stop") }
    }

    func testLateStartAfterLeavingIsStoppedNotShown() async {
        let r = await rig()
        r.ch.fake.set(install, started)
        r.ch.hold(install)
        let task = Task { await r.model.remote.startInstall() }
        await r.until("start held") { r.ch.pending(self.install) == 1 }
        r.model.remote.leave()
        r.ch.release(install, .success(started))
        await task.value
        XCTAssertNil(r.model.remote.installLive)
        await r.until("stopped") { self.ops(r).contains("stop") }
    }

    func testMissingApkIsReportedAndShownState() async {
        let r = await rig()
        XCTAssertEqual(r.model.remote.installState.file, "remote.apk, 2.0 MB")
        XCTAssertEqual(r.model.remote.installState.source, "release")
        r.ch.fake.set(install, failReply("apk"))
        await r.model.remote.startInstall()
        XCTAssertEqual(r.model.remote.desk.note?.key, "m4b.install.err.apk")
        XCTAssertNil(r.model.remote.installLive)
    }

    func testClipboardTokenDeploysTheOnlyAccount() async {
        let r = await rig([
            clip: .object(["ok": .bool(true), "accounts": .array([.object(["id": .string("a1"), "name": .string("Demo")])])]),
            deploy: okReply,
        ])
        r.model.remote.ask(.relayClipboard)
        XCTAssertTrue(r.ch.args(clip).isEmpty)
        await r.model.remote.confirm()
        XCTAssertEqual(r.ch.args(deploy).count, 1)
    }

    func testEmptyClipboardSaysSo() async {
        let r = await rig([clip: failReply("none")])
        r.model.remote.ask(.relayClipboard)
        await r.model.remote.confirm()
        XCTAssertEqual(r.model.remote.desk.note?.key, "m4b.relay.clipNone")
        XCTAssertTrue(r.ch.args(deploy).isEmpty)
    }

    func testPushFilesReadTheArgumentsOfTheirChannelOnly() {
        let files = PushFiles(googleServices: "/a", serviceAccount: "/b")
        XCTAssertEqual(PushFiles(PushFiles.channel, files.args), files)
        XCTAssertNil(PushFiles("ccm:remote-push-remove", files.args))
        XCTAssertNil(PushFiles(PushFiles.channel, [.object(["googleServices": .string("{}")])]))
    }
}
