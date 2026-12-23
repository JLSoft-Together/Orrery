import XCTest
@testable import AppShell
@preconcurrency import OrreryFFI

final class InstancePolicyTests: XCTestCase {
    func testOwnerKeepsAndDoneExitsSilently() {
        XCTAssertEqual(InstancePolicy.action(for: .owner), .keep)
        XCTAssertEqual(InstancePolicy.action(for: .done), .exitSilently)
    }

    func testRefusalsAlertWithTheirOwnMessage() {
        XCTAssertEqual(InstancePolicy.action(for: .declined), .alertAndExit("instance.declined"))
        XCTAssertEqual(InstancePolicy.action(for: .notResponding), .alertAndExit("instance.notResponding"))
        XCTAssertEqual(InstancePolicy.action(for: .legacyRunning), .alertAndExit("instance.legacyRunning"))
        XCTAssertEqual(InstancePolicy.action(for: .inUse), .alertAndExit("instance.inUse"))
    }

    func testPeerEventsMapToShowOrQuit() {
        XCTAssertEqual(InstancePolicy.eventAction(for: .show), .show)
        XCTAssertEqual(InstancePolicy.eventAction(for: .link(url: "agent-monitor://x")), .show)
        XCTAssertEqual(InstancePolicy.eventAction(for: .quit), .quit)
    }

    func testLegacyDetectionUsesTheTauriBundle() {
        let app = { (pid: Int32, bundle: String?, native: Bool) in InstancePolicy.RunningApp(pid: pid, bundle: bundle, native: native) }
        XCTAssertTrue(InstancePolicy.legacyRunning([app(5, nil, false), app(7, "dev.ccm.monitor", false)], own: 1))
        XCTAssertFalse(InstancePolicy.legacyRunning([app(5, "dev.ccm.orrery.shell.dev", false)], own: 1))
        XCTAssertFalse(InstancePolicy.legacyRunning([], own: 1))
    }

    func testTheNewAppIsNotMistakenForTheOldOneWithTheSameBundle() {
        let me = InstancePolicy.RunningApp(pid: 1, bundle: "dev.ccm.monitor", native: false)
        let twin = InstancePolicy.RunningApp(pid: 2, bundle: "dev.ccm.monitor", native: true)
        XCTAssertFalse(InstancePolicy.legacyRunning([me, twin], own: 1))
        XCTAssertTrue(InstancePolicy.isNative(info: ["OrreryFullVersion": "5.0.0"]))
        XCTAssertFalse(InstancePolicy.isNative(info: ["CFBundleShortVersionString": "4.1.1"]))
        XCTAssertFalse(InstancePolicy.isNative(info: nil))
    }

    func testSnapshotRunsAndNonCoreSkipAcquire() {
        XCTAssertTrue(InstancePolicy.shouldAcquire(env: [:], core: true))
        XCTAssertFalse(InstancePolicy.shouldAcquire(env: [:], core: false))
        XCTAssertFalse(InstancePolicy.shouldAcquire(env: ["ORRERY_SNAPSHOT_DIR": "/x"], core: true))
        #if ORRERY_E2E
        let qa = ["ORRERY_E2E_NO_SINGLE": "1", "ORRERY_E2E_TOKEN": "0123456789abcdef"]
        XCTAssertFalse(InstancePolicy.shouldAcquire(env: qa, core: true))
        XCTAssertTrue(InstancePolicy.shouldAcquire(env: ["ORRERY_E2E_NO_SINGLE": "1"], core: true))
        #else
        XCTAssertTrue(InstancePolicy.shouldAcquire(env: ["ORRERY_E2E_NO_SINGLE": "1", "ORRERY_E2E_TOKEN": "0123456789abcdef"], core: true))
        #endif
    }

    func testDataDirPrefersEnvThenDefaults() {
        XCTAssertEqual(InstancePolicy.dataDir(env: ["CCM_DATA_DIR": "/a"], defaults: ["CCM_DATA_DIR": "/b"]), "/a")
        XCTAssertEqual(InstancePolicy.dataDir(env: [:], defaults: ["CCM_DATA_DIR": "/b"]), "/b")
        XCTAssertNil(InstancePolicy.dataDir(env: ["CCM_DATA_DIR": ""], defaults: [:]))
    }

    func testChannelAndVersionComeFromInfoPlistKeys() {
        XCTAssertEqual(InstancePolicy.channelName(info: ["OrreryChannel": "stable"]), "stable")
        XCTAssertEqual(InstancePolicy.channelName(info: ["OrreryChannel": "preview"]), "preview")
        XCTAssertEqual(InstancePolicy.channelName(info: ["OrreryChannel": "qa"]), "preview")
        XCTAssertEqual(InstancePolicy.channelName(info: nil), "preview")
        XCTAssertEqual(InstancePolicy.fullVersion(info: ["OrreryFullVersion": "5.0.0-preview.2", "CFBundleShortVersionString": "5.0.0"]), "5.0.0-preview.2")
        XCTAssertEqual(InstancePolicy.fullVersion(info: ["OrreryFullVersion": "$(ORRERY_FULL_VERSION)", "CFBundleShortVersionString": "5.0.0"]), "5.0.0")
        XCTAssertEqual(InstancePolicy.fullVersion(info: [:]), "0.0.0")
    }
}
