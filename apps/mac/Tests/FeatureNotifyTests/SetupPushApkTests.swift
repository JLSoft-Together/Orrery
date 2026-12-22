import XCTest
import OrreryBridge
@testable import FeatureSettings

@MainActor
final class SetupPushApkTests: XCTestCase {
    private let device = "ccm:remote-push-device"
    private let offer = "ccm:remote-offer-apk"

    private var status: JSONValue {
        .object(["enabled": .bool(true), "running": .bool(true), "devices": .array([
            .object([
                "deviceId": .string("phone-abcd"), "name": .string("Demo"), "model": .string("Pixel"), "push": .string("fcm"), "pushOn": .bool(true),
                "pushContent": .bool(false), "pushContentPhone": .bool(true), "pushContentReady": .bool(true), "pushContentBlocked": .bool(true),
            ]),
        ])])
    }

    private var sessions: JSONValue {
        .array([
            .object(["id": .string("s1"), "startedAt": .number(1), "configName": .string("app"), "apk": .object(["path": .string("/w/build/outputs/a.apk"), "variant": .string("release")])]),
            .object(["id": .string("s2"), "startedAt": .number(2), "apk": .object(["path": .string("/w/build/outputs/b.aab")])]),
            .object(["id": .string("s3"), "startedAt": .number(3)]),
        ])
    }

    private func rig() async -> SetupRig {
        await SetupRig(["ccm:remote-status": status, "ccm:run-sessions": sessions, device: okReply], page: .connect)
    }

    func testContentOnAsksAndOffDoesNot() async {
        let r = await rig()
        let remote = r.model.remote
        let phone = remote.phones[0]
        XCTAssertFalse(phone.contentShown)
        await remote.setContent(phone, true)
        XCTAssertEqual(remote.asking, .includeContent(id: "phone-abcd", name: "Demo (Pixel, abcd)"))
        XCTAssertEqual(r.ch.args(device), [])
        await remote.confirm()
        await remote.setContent(phone, false)
        await remote.setPush(phone, false)
        XCTAssertNil(remote.asking)
        XCTAssertEqual(r.ch.args(device), [
            [.object(["deviceId": .string("phone-abcd"), "content": .bool(true)])],
            [.object(["deviceId": .string("phone-abcd"), "content": .bool(false)])],
            [.object(["deviceId": .string("phone-abcd"), "on": .bool(false)])],
        ])
        XCTAssertTrue(remote.phones[0].pushOn)
    }

    func testPushTestReportsTheOutcome() async {
        let r = await rig()
        let remote = r.model.remote
        r.ch.fake.set("ccm:remote-push-test", failReply("not_configured"))
        await remote.testPush(remote.phones[0])
        XCTAssertEqual(remote.desk.note?.key, "m4b.err.not_configured")
        r.ch.fake.set("ccm:remote-push-test", okReply)
        await remote.testPush(remote.phones[0])
        XCTAssertEqual(remote.desk.note?.key, "m4b.push.sent")
    }

    func testOnlyBuiltApksAreOfferedAndSendingAsksOnce() async {
        let r = await rig()
        let remote = r.model.remote
        XCTAssertEqual(remote.builtApks.map(\.id), ["s1"])
        XCTAssertEqual(remote.builtApks.first?.name, "app release")
        remote.ask(.sendApk(id: "s1", name: "app release"))
        remote.dropAsk()
        await remote.confirm()
        XCTAssertEqual(r.ch.args(offer), [])
        r.ch.fake.set(offer, .object(["ok": .bool(true), "sent": .number(2)]))
        remote.ask(.sendApk(id: "s1", name: "app release"))
        await remote.confirm()
        XCTAssertEqual(r.ch.args(offer), [[.string("s1")]])
        XCTAssertEqual(remote.desk.note, SetupNote("m4b.apk.sent", ok: true, arg: "2"))
    }

    func testApkRefusalsHaveTheirOwnText() async {
        let r = await rig()
        let remote = r.model.remote
        for code in ["outside", "invalid", "lan"] {
            r.ch.fake.set(offer, failReply(code))
            remote.ask(.sendApk(id: "s1", name: "a"))
            await remote.confirm()
            XCTAssertEqual(remote.desk.note?.key, "m4b.apk.err.\(code)")
        }
    }
}
