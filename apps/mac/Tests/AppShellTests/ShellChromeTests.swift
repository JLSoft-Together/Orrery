import AppKit
import OrreryFFI
import XCTest
import OrreryBridge
import OrreryUI
@testable import Router
@testable import AppShell

private final class FakeShare: ShareBackend, @unchecked Sendable {
    var on: Bool
    var writes: [Bool] = []

    init(on: Bool = false) { self.on = on }

    func isOn() -> Bool { on }

    func set(_ value: Bool) -> Bool {
        on = value
        writes.append(value)
        return value
    }
}

@MainActor
final class ShareStateTests: XCTestCase {
    func testAttachReadsStoredState() {
        let s = ShareState()
        s.attach(FakeShare(on: true))
        XCTAssertTrue(s.on)
    }

    func testToggleWritesThroughBackend() {
        let backend = FakeShare()
        let s = ShareState()
        s.attach(backend)
        s.toggle()
        s.toggle()
        XCTAssertEqual(backend.writes, [true, false])
        XCTAssertFalse(s.on)
    }

    func testToggleBeforeAttachThenAttachKeepsOn() {
        let s = ShareState()
        s.toggle()
        XCTAssertTrue(s.on)
        let backend = FakeShare()
        s.attach(backend)
        XCTAssertTrue(s.on)
        XCTAssertEqual(backend.writes, [true])
    }

    func testShownMasksOnlyWhenOn() {
        let s = ShareState()
        XCTAssertEqual(s.shown("/Users/jin/work"), "/Users/jin/work")
        XCTAssertEqual(s.shownName("jin"), "jin")
        s.set(true)
        XCTAssertFalse(s.shown("/Users/jin/work").contains("jin"))
        XCTAssertFalse(s.shown("mail jin@example.com now").contains("jin@example.com"))
        XCTAssertNotEqual(s.shownName("jin"), "jin")
    }
}

final class SysSampleTests: XCTestCase {
    func testPercentFromDeltas() {
        let a = CpuTicks(busy: 100, total: 1000)
        let b = CpuTicks(busy: 150, total: 1100)
        XCTAssertEqual(SysSample.percent(a, b), 50)
        XCTAssertNil(SysSample.percent(nil, b))
        XCTAssertNil(SysSample.percent(b, b))
        XCTAssertNil(SysSample.percent(b, a))
    }

    func testWarnAtEightyFive() {
        XCTAssertFalse(SysSample.warn(84))
        XCTAssertTrue(SysSample.warn(85))
    }

    func testRealSampleParses() {
        XCTAssertNotNil(SysSample.cpuTicks())
    }
}

final class QuotaLevelTests: XCTestCase {
    func testStatusBands() {
        XCTAssertEqual(QuotaLevel.status(10), .done)
        XCTAssertEqual(QuotaLevel.status(70), .waiting)
        XCTAssertEqual(QuotaLevel.status(95), .error)
    }

    func testStaleAfterThirtyMinutes() {
        let now = Date()
        let fresh = PlanLimits(updatedAt: ISO8601DateFormatter().string(from: now.addingTimeInterval(-60)))
        let old = PlanLimits(updatedAt: ISO8601DateFormatter().string(from: now.addingTimeInterval(-31 * 60)))
        XCTAssertFalse(QuotaLevel.stale(fresh, now: now))
        XCTAssertTrue(QuotaLevel.stale(old, now: now))
        XCTAssertFalse(QuotaLevel.stale(nil, now: now))
    }
}

final class ShellCommandTests: XCTestCase {
    func testNewCommandsHaveShortcutsAndIcons() {
        for c in [CommandId.toggleRail, .filterRail, .shareMode] {
            XCTAssertNotNil(c.shortcut, c.rawValue)
            XCTAssertEqual(c.shortcut?.mods.contains(.option), true)
        }
        XCTAssertEqual(CommandId.shareMode.shortcut?.display, "⌃⌥H")
    }

    func testShareModeIsRoutedFromRegistry() {
        XCTAssertEqual(RegistryCommands.resolve("wsShareMode"), .shareMode)
        XCTAssertTrue(RegistryCommands.mapped.contains(.shareMode))
    }

    @MainActor func testViewMenuListsRailToggles() {
        let router = CommandRouter(perform: { _ in })
        let target = MenuTarget(router: router, state: { _ in MenuItemState() })
        let menu = MenuController(target: target, specJson: { menuSpecJson(overridesJson: nil) }).makeMenu()
        let ids = menu.items.flatMap { $0.submenu?.items ?? [] }.compactMap { $0.representedObject as? String }
        XCTAssertTrue(ids.contains(CommandId.toggleRail.rawValue))
        XCTAssertTrue(ids.contains(CommandId.filterRail.rawValue))
        XCTAssertTrue(ids.contains("wsShareMode"))
    }
}
