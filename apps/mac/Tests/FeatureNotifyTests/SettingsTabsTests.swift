import AppKit
import SwiftUI
import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureSettings

@MainActor
final class SettingsTabsTests: XCTestCase {
    private func model(env: SettingsEnv = .mac) -> SettingsModel {
        let d = UserDefaults(suiteName: "tabs-\(UUID().uuidString)")!
        return SettingsModel(theme: ThemeStore(defaults: d), env: env, defaults: d)
    }

    func testEveryPageHasItsTabs() {
        let want: [SettingsPage: [String]] = [
            .general: [], .appearance: ["theme", "layout"], .terminal: [], .notify: ["events", "quiet", "remind", "push"], .shortcuts: [],
            .remote: ["phones", "away", "share", "security"], .telegram: ["bot", "times", "routes", "templates"], .devices: [],
            .agents: ["session", "accounts", "hooks"], .about: [],
        ]
        XCTAssertEqual(want.count, SettingsPage.allCases.count)
        for p in SettingsPage.allCases { XCTAssertEqual(p.tabs.map(\.id), want[p], p.id) }
    }

    func testEveryEntryPointsAtATabOfItsPage() {
        for e in SettingsRegistry.index {
            let id = e.page.tab(of: e.id)
            XCTAssertTrue(e.page.tabs.isEmpty ? id.isEmpty : e.page.tabs.contains { $0.id == id }, "\(e.page.id) \(e.id)")
        }
    }

    func testNavListsEveryPageOnce() {
        let listed = SettingsNavGroup.all.flatMap(\.pages)
        XCTAssertEqual(listed.count, SettingsPage.allCases.count)
        XCTAssertEqual(Set(listed), Set(SettingsPage.allCases))
        XCTAssertEqual(SettingsNavGroup.all.map(\.titleKey), ["k1.nav.app", "k1.nav.connect", "k1.nav.agent", "k1.nav.machine"])
    }

    func testTabResetsOnPageChangeAndStaysOnTheSamePage() {
        let m = model()
        m.select(.remote)
        XCTAssertEqual(m.tab, "phones")
        m.setTab("security")
        m.select(.remote)
        XCTAssertEqual(m.tab, "security")
        m.setTab("nope")
        XCTAssertEqual(m.tab, "security")
        m.select(.telegram)
        XCTAssertEqual(m.tab, "bot")
        m.select(.remote)
        XCTAssertEqual(m.tab, "phones")
    }

    func testSwitchingTabsKeepsTheWorkOfThePageAndSwitchingPageLeavesIt() async {
        let r = await SetupRig(page: .agents)
        r.model.github.token = "typed"
        r.model.setTab("accounts")
        r.model.setTab("hooks")
        r.model.setTab("session")
        XCTAssertEqual(r.model.github.token, "typed")
        r.model.page = .telegram
        XCTAssertEqual(r.model.github.token, "")
        r.model.telegram.templateLabel = "draft"
        r.model.setTab("templates")
        r.model.setTab("routes")
        XCTAssertEqual(r.model.telegram.templateLabel, "draft")
        r.model.page = .remote
        XCTAssertEqual(r.model.telegram.templateLabel, "")
        r.model.remote.trustText = "10.0.0.0/8"
        r.model.setTab("security")
        r.model.setTab("away")
        XCTAssertEqual(r.model.remote.trustText, "10.0.0.0/8")
        r.model.page = .general
        XCTAssertEqual(r.model.remote.trustText, "")
    }

    func testBadgesCountOnlyWhatExists() async {
        let r = await SetupRig(page: .remote)
        XCTAssertEqual(r.model.tabCount("phones"), 2)
        XCTAssertNil(r.model.tabCount("away"))
        r.model.page = .telegram
        r.model.channels.put("ccm:telegram-state", .object(["configured": .bool(true), "routes": .array([])]))
        XCTAssertNil(r.model.tabCount("routes"))
        XCTAssertNil(r.model.tabCount("templates"))
    }

    func testClosingTheTelegramSheetKeepsThePageListening() async {
        let r = await SetupRig(page: .telegram)
        r.model.open(.telegram)
        await r.until { r.model.teleSheet.isOpen }
        r.model.closeDialog()
        r.model.channels.put("ccm:telegram-state", .object(["configured": .bool(true), "pairCode": .string("123456"), "pairUntil": .number((Date().timeIntervalSince1970 + 600) * 1000)]))
        XCTAssertNotNil(r.model.telegram.pairing)
    }

    private struct Node {
        var id: String
        var selected: Bool
        var role: String
        var element: NSObject
    }

    private func nodes(_ host: NSView) -> [Node] {
        var out: [Node] = []
        func walk(_ any: Any, _ depth: Int) {
            guard depth < 60, let obj = any as? NSObject else { return }
            if obj.responds(to: NSSelectorFromString("accessibilityIdentifier")), let id = obj.value(forKey: "accessibilityIdentifier") as? String, !id.isEmpty {
                let selected = obj.responds(to: NSSelectorFromString("isAccessibilitySelected")) && (obj.value(forKey: "accessibilitySelected") as? Bool) == true
                let role = obj.responds(to: NSSelectorFromString("accessibilityRole")) ? obj.value(forKey: "accessibilityRole") as? String ?? "" : ""
                out.append(Node(id: id, selected: selected, role: role, element: obj))
            }
            if obj.responds(to: NSSelectorFromString("accessibilityChildren")), let kids = obj.value(forKey: "accessibilityChildren") as? [Any] {
                for k in kids { walk(k, depth + 1) }
            }
        }
        walk(host, 0)
        return out
    }

    private func settle(_ host: NSView) {
        for _ in 0..<12 {
            host.layoutSubtreeIfNeeded()
            RunLoop.main.run(until: Date().addingTimeInterval(0.05))
        }
    }

    func testTabBarExposesRoleStateAndPressingChangesTheContent() async throws {
        NSApplication.shared.accessibilitySetValue(true, forAttribute: NSAccessibility.Attribute(rawValue: "AXEnhancedUserInterface"))
        let r = await SetupRig(page: .notify)
        let theme = ThemeStore(defaults: UserDefaults(suiteName: "tabs-ax-\(UUID().uuidString)")!)
        let host = NSHostingView(rootView: SettingsContent(model: r.model).environment(theme).frame(width: 800, height: 1200))
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 800, height: 1200), styleMask: [.titled], backing: .buffered, defer: false)
        window.contentView = host
        window.orderFront(nil)
        defer { window.orderOut(nil) }
        settle(host)
        var tree = nodes(host)
        try XCTSkipIf(tree.isEmpty, "no accessibility tree in this session")
        let events = try XCTUnwrap(tree.first { $0.id == "kit.tab.settings-events" })
        let quiet = try XCTUnwrap(tree.first { $0.id == "kit.tab.settings-quiet" })
        XCTAssertEqual(events.role, "AXButton")
        XCTAssertTrue(events.selected)
        XCTAssertFalse(quiet.selected)
        XCTAssertTrue(tree.contains { $0.id == "kit.switch.settings.field.ccm.sound" })
        _ = quiet.element.perform(NSSelectorFromString("accessibilityPerformPress"))
        settle(host)
        XCTAssertEqual(r.model.tab, "quiet")
        tree = nodes(host)
        XCTAssertTrue(tree.first { $0.id == "kit.tab.settings-quiet" }?.selected == true)
        XCTAssertFalse(tree.contains { $0.id == "kit.switch.settings.field.ccm.sound" })
        XCTAssertTrue(tree.contains { $0.id == "kit.switch.settings.field.ccm.quiet.enabled" })
    }

    func testLockedPageShowsNoTabBar() async throws {
        NSApplication.shared.accessibilitySetValue(true, forAttribute: NSAccessibility.Attribute(rawValue: "AXEnhancedUserInterface"))
        let m = model(env: SettingsEnv(remote: false, devices: false))
        m.select(.remote)
        let theme = ThemeStore(defaults: UserDefaults(suiteName: "tabs-lock-\(UUID().uuidString)")!)
        let host = NSHostingView(rootView: SettingsContent(model: m).environment(theme).frame(width: 800, height: 700))
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 800, height: 700), styleMask: [.titled], backing: .buffered, defer: false)
        window.contentView = host
        window.orderFront(nil)
        defer { window.orderOut(nil) }
        settle(host)
        let ids = nodes(host).map(\.id)
        try XCTSkipIf(ids.isEmpty, "no accessibility tree in this session")
        XCTAssertFalse(ids.contains { $0.hasPrefix("kit.tab.settings-") })
    }
}
