import XCTest
@testable import OrreryUI

final class HostL10nTests: XCTestCase {
    override func tearDown() {
        HostL10n.setLanguage(.system)
        super.tearDown()
    }

    func testLocaleSwitchAndCache() {
        HostL10n.setLanguage(.en)
        XCTAssertEqual(HostL10n.t("host.tray.quit"), "Quit")
        HostL10n.setLanguage(.vi)
        XCTAssertEqual(HostL10n.t("host.tray.quit"), "Thoát")
        XCTAssertEqual(HostL10n.t("host.tray.waiting", ["n": 3]), "Chờ chủ nhân (3)")
        HostL10n.setLanguage(.en)
        XCTAssertEqual(HostL10n.t("host.tray.login"), "Open at login")
        XCTAssertEqual(HostL10n.t("host.desk.backup.title", ["n": 2]), "Import 2 sections and restart Orrery?")
    }

    func testResolverIsCachedUntilInvalidated() {
        let calls = CallCounter()
        let original = HostL10n.resolver
        defer { HostL10n.resolver = original }
        HostL10n.resolver = { _, key, _ in calls.bump(); return "x:\(key)" }
        HostL10n.setLanguage(.en)
        XCTAssertEqual(HostL10n.t("host.k"), "x:host.k")
        XCTAssertEqual(HostL10n.t("host.k"), "x:host.k")
        XCTAssertEqual(calls.value, 1)
        HostL10n.invalidate()
        _ = HostL10n.t("host.k")
        XCTAssertEqual(calls.value, 2)
    }
}

final class CallCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var n = 0
    func bump() { lock.lock(); n += 1; lock.unlock() }
    var value: Int { lock.lock(); defer { lock.unlock() }; return n }
}
