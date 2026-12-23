import XCTest
@testable import OrreryBridge

final class CoreIdentityTests: XCTestCase {
    private let base = URL(fileURLWithPath: "/Users/x/Library/Application Support")

    func testNothingClaimedMeansDev() {
        XCTAssertEqual(CoreEnv.identity, .dev)
        XCTAssertFalse(CoreEnv.ownsRealData(CoreEnv.identity, env: [:]))
    }

    func testOnlyTheRealAppUsesTheRealKeychain() {
        XCTAssertEqual(CoreEnv.keychain(.real), .real)
        XCTAssertEqual(CoreEnv.keychain(.dev), .isolated)
        for key in ["CCM_E2E_ISOLATED", "ORRERY_E2E_TOKEN", "ORRERY_SNAPSHOT_DIR"] {
            XCTAssertEqual(CoreEnv.keychain(CoreEnv.identity(releaseBuild: true, bundleId: "dev.ccm.monitor", env: [key: "1"]), env: [key: "1"]), .memory, key)
        }
    }

    func testOnlyAReleaseBuildOfAReleaseBundleIsReal() {
        XCTAssertEqual(CoreEnv.identity(releaseBuild: true, bundleId: "dev.ccm.monitor", env: [:]), .real)
        XCTAssertEqual(CoreEnv.identity(releaseBuild: true, bundleId: "dev.ccm.monitor.preview", env: [:]), .real)
        XCTAssertEqual(CoreEnv.identity(releaseBuild: false, bundleId: "dev.ccm.monitor", env: [:]), .dev)
        for id in ["dev.ccm.orrery.shell", "dev.ccm.orrery.shell.dev", "com.apple.dt.xctest.tool", nil] {
            XCTAssertEqual(CoreEnv.identity(releaseBuild: true, bundleId: id, env: [:]), .dev)
        }
        XCTAssertEqual(CoreEnv.identity(releaseBuild: true, bundleId: Bundle.main.bundleIdentifier, env: [:]), .dev)
    }

    func testTestAndFixtureRunsOfAReleaseBuildStayDev() {
        for key in ["ORRERY_E2E", "ORRERY_E2E_TOKEN", "ORRERY_SNAPSHOT_DIR", "CCM_E2E_ISOLATED", "XCTestConfigurationFilePath"] {
            XCTAssertEqual(CoreEnv.identity(releaseBuild: true, bundleId: "dev.ccm.monitor", env: [key: "1"]), .dev, key)
        }
        XCTAssertEqual(CoreEnv.identity(releaseBuild: true, bundleId: "dev.ccm.monitor", env: ["ORRERY_SOURCE": "fixture"]), .dev)
        XCTAssertEqual(CoreEnv.identity(releaseBuild: true, bundleId: "dev.ccm.monitor", env: ["ORRERY_E2E": ""]), .real)
    }

    func testRealDefaultsMatchTheInstalledAppAndEnvWins() {
        XCTAssertEqual(CoreEnv.defaults([:], appSupport: base, identity: .real), [
            "CCM_DATA_DIR": "/Users/x/Library/Application Support/ccm", "CCM_PORT": "4317", "CCM_KEYRING_SERVICE": "Orrery",
        ])
        let env = ["CCM_DATA_DIR": "/tmp/a", "CCM_PORT": "4419", "CCM_KEYRING_SERVICE": "Mine"]
        XCTAssertEqual(CoreEnv.defaults(env, appSupport: base, identity: .real), [:])
        XCTAssertFalse(CoreEnv.ownsRealData(.real, env: env))
        XCTAssertTrue(CoreEnv.ownsRealData(.real, env: ["CCM_DATA_DIR": " "]))
    }

    func testDevNeverTakesTheRealFolderPortOrKeyringEvenFromEnv() {
        let env = ["CCM_DATA_DIR": "/Users/x/Library/Application Support/CCM/", "CCM_PORT": " 4317 ", "CCM_KEYRING_SERVICE": "Orrery"]
        XCTAssertEqual(CoreEnv.defaults(env, appSupport: base), [
            "CCM_DATA_DIR": "/Users/x/Library/Application Support/ccm-native-dev", "CCM_PORT": "4427", "CCM_KEYRING_SERVICE": "Orrery Dev",
        ])
        XCTAssertEqual(CoreEnv.defaults(["CCM_DATA_DIR": "/tmp/a", "CCM_PORT": "5000", "CCM_KEYRING_SERVICE": "Orrery E2E"], appSupport: base), [:])
    }

    func testProcessEnvironmentSeesAppliedValues() {
        CoreEnv.apply(["ORRERY_A3_PROBE": "seen"])
        defer { unsetenv("ORRERY_A3_PROBE") }
        XCTAssertEqual(ProcessInfo.processInfo.environment["ORRERY_A3_PROBE"], "seen")
    }

    func testPortComesFromDefaultsThenEnv() {
        XCTAssertEqual(CoreEnv.resolvedPort(env: ["CCM_PORT": "4317"], defaults: ["CCM_PORT": "4427"]), 4427)
        XCTAssertEqual(CoreEnv.resolvedPort(env: ["CCM_PORT": " 5000 "], defaults: [:]), 5000)
        XCTAssertNil(CoreEnv.resolvedPort(env: ["CCM_PORT": "x"], defaults: [:]))
    }

    func testOnlyTheReleaseConfigCarriesAReleaseBundleId() throws {
        let file = URL(fileURLWithPath: #filePath).deletingLastPathComponent().appendingPathComponent("../../project.yml")
        let lines = try String(contentsOf: file, encoding: .utf8).split(separator: "\n").map { $0.trimmingCharacters(in: .whitespaces) }
        var config = ""
        var seen: [String: [String]] = [:]
        for line in lines {
            if ["Debug:", "QA:", "Release:"].contains(line) { config = String(line.dropLast()) }
            if line.hasPrefix("PRODUCT_BUNDLE_IDENTIFIER: ") { seen[config, default: []].append(String(line.dropFirst(27))) }
        }
        XCTAssertEqual(Set(seen["Release"] ?? []), CoreEnv.releaseBundles)
        XCTAssertEqual(seen["Debug"], ["dev.ccm.orrery.shell.dev"])
        XCTAssertEqual(seen["QA"], ["dev.ccm.orrery.shell"])
    }
}
