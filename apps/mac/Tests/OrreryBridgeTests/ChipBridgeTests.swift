import XCTest
@testable import OrreryBridge

final class ChipBridgeTests: XCTestCase {
    private func status(enabled: Bool, devices: [JSONValue]) -> JSONValue {
        .object(["enabled": .bool(enabled), "devices": .array(devices)])
    }

    private func device(_ state: String, push: String = "none", pushOn: Bool = true) -> JSONValue {
        .object(["state": .string(state), "push": .string(push), "pushOn": .bool(pushOn)])
    }

    func testPhoneHiddenWhenRemoteOff() {
        let chip = ChipCore.phone(status: status(enabled: false, devices: [device("connected")]), blocks: .array([]))
        XCTAssertEqual(chip?.show, false)
    }

    func testPhoneLiveCountsConnected() {
        let chip = ChipCore.phone(status: status(enabled: true, devices: [device("connected"), device("paired"), device("revoked")]), blocks: .array([]))
        XCTAssertEqual(chip?.show, true)
        XCTAssertEqual(chip?.tone, .live)
        XCTAssertEqual(chip?.count, 1)
        XCTAssertEqual(chip?.paired, 2)
    }

    func testPhoneAlertFromRecentAutoBlock() {
        let now = Date()
        let block: JSONValue = .object(["key": .string("k"), "source": .string("auto"), "at": .number(now.timeIntervalSince1970 - 60)])
        let chip = ChipCore.phone(status: status(enabled: true, devices: [device("paired")]), blocks: .array([block]), now: now)
        XCTAssertEqual(chip?.tone, .alert)
        XCTAssertEqual(chip?.blocked, 1)
        let manual: JSONValue = .object(["key": .string("k"), "source": .string("manual"), "at": .number(now.timeIntervalSince1970 - 60)])
        XCTAssertEqual(ChipCore.phone(status: status(enabled: true, devices: [device("paired")]), blocks: .array([manual]), now: now)?.tone, .idle)
    }

    func testPhonePushMuted() {
        let chip = ChipCore.phone(status: status(enabled: true, devices: [device("paired", push: "fcm", pushOn: false)]), blocks: .array([]))
        XCTAssertEqual(chip?.pushMuted, true)
    }

    func testCliRowsFlagOnlyOlder() {
        let rows = ChipCore.cliRows(.object(["claude": .string("1.0.0"), "codex": .string("99.0.0")]))
        XCTAssertEqual(rows.map(\.id), ["claude", "codex"])
        XCTAssertEqual(rows[0].outdated, true)
        XCTAssertEqual(rows[1].outdated, false)
        XCTAssertEqual(rows[1].newer, true)
        XCTAssertTrue(ChipCore.cliRows(.null).isEmpty)
    }

    func testCliCommandsAreFixed() {
        XCTAssertEqual(ChipCore.updateCommand("claude"), "claude update")
        XCTAssertEqual(ChipCore.doctorCommand("codex"), "codex doctor")
    }
}
