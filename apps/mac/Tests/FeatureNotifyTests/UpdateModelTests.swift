import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureSettings

@MainActor
final class UpdateModelTests: XCTestCase {
    private func state(_ phase: String, error: String? = nil, size: Int = 1_048_576, progress: (Int, Int)? = nil, kind: String = "mac", canDownload: Bool = true, asset: Bool = true) -> JSONValue {
        var o: [String: JSONValue] = [
            "current": .string("5.0.0"), "kind": .string(kind), "canDownload": .bool(canDownload), "phase": .string(phase),
            "release": .object(["version": .string("5.0.1"), "name": .string("r"), "notes": .string("n"), "asset": asset ? .object(["name": .string("Orrery_5.0.1_arm64.dmg"), "size": .number(Double(size))]) : .null]),
            "checkedAt": .number(1_765_800_000_000), "autoCheck": .bool(true), "skipped": .null,
            "error": error.map { .string($0) } ?? .null,
        ]
        if let progress { o["progress"] = .object(["received": .number(Double(progress.0)), "total": .number(Double(progress.1)), "bps": .number(2_097_152)]) }
        return .object(o)
    }

    private func make(_ replies: [String: JSONValue]) -> (UpdateModel, FakeChannels) {
        let fake = FakeChannels(replies)
        let m = UpdateModel(hub: ChannelHub(channels: fake))
        return (m, fake)
    }

    func testUnknownSizeMeansNoFraction() {
        let known = UpdateSnapshot(state("downloading", progress: (524_288, 1_048_576)))
        XCTAssertEqual(known.fraction, 0.5)
        XCTAssertEqual(known.percent, 50)
        let unknown = UpdateSnapshot(state("downloading", size: 0, progress: (524_288, 0)))
        XCTAssertNil(unknown.fraction)
        XCTAssertNil(unknown.percent)
        XCTAssertEqual(unknown.megabytesReceived, "0.5")
        XCTAssertEqual(unknown.megabytesPerSecond, "2.0")
    }

    func testNewErrorCodesHaveEnAndViStrings() {
        let codes = ["signature", "digest", "no-digest", "asset-name", "no-key", "min-os", "channel", "feed", "not-newer"]
        for lang in [AppLanguage.en, .vi] {
            L.language = lang
            for c in codes {
                let key = UpdateSnapshot(state("error", error: c)).errorKey
                XCTAssertEqual(key, "upd.error.\(c)")
                XCTAssertNotEqual(L.s(key!), key, "\(lang) \(c)")
            }
            XCTAssertEqual(UpdateSnapshot(state("error", error: "zzz")).errorKey, "upd.error.unknown")
            XCTAssertNotEqual(L.s("upd.error.unknown"), "upd.error.unknown")
            for k in ["upd.keychain", "upd.quit.title", "upd.quit.message", "upd.quit.confirm", "upd.downloadingUnknown"] {
                XCTAssertNotEqual(L.s(k), k, "\(lang) \(k)")
            }
        }
        L.language = .system
    }

    func testPageOnlyRules() {
        XCTAssertFalse(UpdateSnapshot(state("available")).pageOnly)
        XCTAssertTrue(UpdateSnapshot(state("available", canDownload: false)).pageOnly)
        XCTAssertTrue(UpdateSnapshot(state("available", asset: false)).pageOnly)
        XCTAssertTrue(UpdateSnapshot(state("error", error: "no-digest")).pageOnly)
        XCTAssertTrue(UpdateSnapshot(state("error", error: "no-key")).pageOnly)
        XCTAssertFalse(UpdateSnapshot(state("error", error: "signature")).pageOnly)
        XCTAssertTrue(UpdateSnapshot(state("error", error: "install")).showFile)
    }

    func testCheckDownloadFlow() async {
        let (m, fake) = make(["ccm:update-state": state("none"), "ccm:update-check": state("available"), "ccm:update-download": state("ready")])
        await m.refresh()
        XCTAssertEqual(m.snapshot?.phase, "none")
        await m.check()
        XCTAssertEqual(m.snapshot?.phase, "available")
        XCTAssertTrue(m.snapshot?.hasRelease == true)
        await m.download()
        XCTAssertEqual(m.snapshot?.phase, "ready")
        XCTAssertEqual(fake.called("ccm:update-check"), 1)
        XCTAssertEqual(fake.called("ccm:update-download"), 1)
        XCTAssertFalse(m.checking)
    }

    func testInstallNeedsConfirmAndReadyPhase() async {
        let (m, fake) = make(["ccm:update-state": state("available"), "ccm:update-install": state("installing")])
        await m.refresh()
        m.requestInstall()
        XCTAssertFalse(m.confirmQuit)
        await m.confirmInstall()
        XCTAssertEqual(fake.called("ccm:update-install"), 0)
        fake.set("ccm:update-state", state("ready"))
        await m.refresh()
        m.requestInstall()
        XCTAssertTrue(m.confirmQuit)
        m.cancelInstall()
        XCTAssertFalse(m.confirmQuit)
        XCTAssertEqual(fake.called("ccm:update-install"), 0)
        m.requestInstall()
        await m.confirmInstall()
        XCTAssertFalse(m.confirmQuit)
        XCTAssertEqual(fake.called("ccm:update-install"), 1)
        XCTAssertEqual(m.snapshot?.phase, "installing")
    }

    func testEventUpdatesStateAndIgnoresOthers() async {
        let fake = FakeChannels(["ccm:update-state": state("available")])
        let hub = ChannelHub(channels: fake)
        let m = UpdateModel(hub: hub)
        await m.refresh()
        hub.emit(ChannelEvent(name: "ccm:other", payload: state("ready")))
        XCTAssertEqual(m.snapshot?.phase, "available")
        hub.emit(ChannelEvent(name: UpdateModel.eventName, payload: state("error", error: "digest")))
        XCTAssertEqual(m.snapshot?.error, "digest")
        m.stopListening()
        hub.emit(ChannelEvent(name: UpdateModel.eventName, payload: state("ready")))
        XCTAssertEqual(m.snapshot?.phase, "error")
    }

    func testFailureKeepsLastSnapshotAndOfflineFirstLoadFails() async {
        let (m, fake) = make(["ccm:update-state": state("none")])
        await m.refresh()
        fake.fail("ccm:update-check", .failed("boom"))
        await m.check()
        XCTAssertEqual(m.snapshot?.phase, "none")
        XCTAssertNotNil(m.callError)
        let off = UpdateModel()
        await off.refresh()
        XCTAssertEqual(off.load.error, .offline)
    }

    func testSettingsModelRefreshLoadsUpdateOnDataPage() async {
        let d = UserDefaults(suiteName: "up-\(UUID().uuidString)")!
        let s = SettingsModel(theme: ThemeStore(defaults: d), defaults: d)
        let fake = FakeChannels(SettingsFixtures.replies)
        s.hub = ChannelHub(channels: fake)
        s.page = .about
        await s.refreshPage()
        XCTAssertEqual(s.update.snapshot?.current, "0.120.0")
        XCTAssertEqual(fake.called("ccm:update-state"), 1)
    }

    func testPushedEventsFollowDownloadWithoutPolling() async {
        let (m, fake) = make(["ccm:update-state": state("downloading", progress: (100, 1000))])
        await m.refresh()
        XCTAssertEqual(m.snapshot?.phase, "downloading")
        m.hub?.emit(ChannelEvent(name: UpdateModel.eventName, payload: state("downloading", progress: (600, 1000))))
        XCTAssertEqual(m.snapshot?.percent, 60)
        m.hub?.emit(ChannelEvent(name: UpdateModel.eventName, payload: state("ready")))
        XCTAssertEqual(m.snapshot?.phase, "ready")
        m.hub?.emit(ChannelEvent(name: UpdateModel.eventName, payload: state("error", error: "digest")))
        XCTAssertEqual(m.snapshot?.errorKey, "upd.error.digest")
        m.hub?.emit(ChannelEvent(name: "ccm:other", payload: state("none")))
        XCTAssertEqual(m.snapshot?.phase, "error")
        try? await Task.sleep(for: .milliseconds(1_300))
        XCTAssertEqual(fake.called("ccm:update-state"), 1)
        m.stopListening()
        m.hub?.emit(ChannelEvent(name: UpdateModel.eventName, payload: state("ready")))
        XCTAssertEqual(m.snapshot?.phase, "error")
    }
}
