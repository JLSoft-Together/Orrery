import XCTest
import SwiftUI
import AppKit
import OrreryBridge
@testable import OrreryUI
@testable import FeatureSettings

@MainActor
final class SettingsAppearanceAXTests: XCTestCase {
    private func defaults() -> UserDefaults { UserDefaults(suiteName: "ax-\(UUID().uuidString)")! }

    private func axIDs(_ m: SettingsModel, theme: ThemeStore) -> Set<String> {
        NSApplication.shared.accessibilitySetValue(true, forAttribute: NSAccessibility.Attribute(rawValue: "AXEnhancedUserInterface"))
        let host = NSHostingView(rootView: SettingsView(model: m).overlay { SettingsDialogLayer(model: m) }.environment(theme).frame(width: 1000, height: 6000))
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1000, height: 6000), styleMask: [.titled], backing: .buffered, defer: false)
        window.contentView = host
        host.frame = NSRect(x: 0, y: 0, width: 1000, height: 6000)
        window.orderFront(nil)
        for _ in 0..<14 {
            host.layoutSubtreeIfNeeded()
            RunLoop.main.run(until: Date().addingTimeInterval(0.05))
        }
        var out = Set<String>()
        func walk(_ any: Any, _ depth: Int) {
            guard depth < 70, let obj = any as? NSObject else { return }
            if obj.responds(to: NSSelectorFromString("accessibilityIdentifier")), let id = obj.value(forKey: "accessibilityIdentifier") as? String, !id.isEmpty { out.insert(id) }
            if obj.responds(to: NSSelectorFromString("accessibilityChildren")), let kids = obj.value(forKey: "accessibilityChildren") as? [Any] {
                for k in kids { walk(k, depth + 1) }
            }
        }
        walk(host, 0)
        window.orderOut(nil)
        return out
    }

    func testAppearancePageExposesPaletteModeAndBuilderIds() throws {
        let d = defaults()
        let theme = ThemeStore(defaults: d, override: "mist-dark", osReducedMotion: false)
        let m = SettingsModel(theme: theme, defaults: d)
        m.page = .appearance
        m.setTab("layout")
        var ids = axIDs(m, theme: theme)
        try XCTSkipIf(ids.isEmpty, "no accessibility tree in this session")
        XCTAssertTrue(ids.contains("kit.segmented.settings-density.regular"))
        XCTAssertTrue(ids.contains("kit.switch.settings-footer-sys"))
        m.setTab("theme")
        ids = axIDs(m, theme: theme)
        for c in ThemePicker.mainCards { XCTAssertTrue(ids.contains("kit.row.palette-\(c.theme)"), "\(c.theme) \(ids.sorted())") }
        XCTAssertTrue(ids.contains("kit.segmented.settings-mode.system"))
        XCTAssertTrue(ids.contains("kit.switch.settings-stars"))
        XCTAssertTrue(ids.contains("kit.button.palette-view-all"))
        XCTAssertFalse(ids.contains("kit.row.palette-dracula"))
        theme.pick(ThemePicker.cards.first { $0.theme == "custom" }!)
        ids = axIDs(m, theme: theme)
        XCTAssertTrue(ids.contains("kit.button.custom-theme-accent"), "\(ids.sorted())")
        XCTAssertTrue(ids.contains("kit.switch.custom-theme-autoglow"))
        XCTAssertTrue(ids.contains("kit.button.custom-theme-reset"), "\(ids.sorted())")
        theme.pick(ThemePicker.cards.first { $0.theme == "random" }!)
        ids = axIDs(m, theme: theme)
        XCTAssertTrue(ids.contains("kit.button.random-reshuffle"))
        XCTAssertTrue(ids.contains("kit.button.random-keep"))
        m.appearance.viewAll = true
        ids = axIDs(m, theme: theme)
        XCTAssertTrue(ids.contains("kit.row.palette-dracula"))
        XCTAssertEqual(ids.filter { $0.hasPrefix("kit.row.palette-") }.count, 23)
    }

    func testShortcutsPageAndDialogExposeIds() throws {
        let d = defaults()
        let theme = ThemeStore(defaults: d)
        let m = SettingsModel(theme: theme, defaults: d)
        m.page = .shortcuts
        var ids = axIDs(m, theme: theme)
        try XCTSkipIf(ids.isEmpty, "no accessibility tree in this session")
        XCTAssertTrue(ids.contains("kit.keycapture.shortcut-wsNew"), "\(ids.sorted())")
        XCTAssertFalse(ids.contains("kit.button.shortcuts-reset-all"))
        _ = m.shortcuts.apply("wsNotes", keys: ["Mod", "Shift", "N"])
        ids = axIDs(m, theme: theme)
        XCTAssertTrue(ids.contains("kit.button.shortcuts-reset-all"))
        XCTAssertTrue(ids.contains("kit.chip.shortcut-changed-wsNotes") || ids.contains("kit.button.shortcut-reset-wsNotes"))
        m.open(.shortcuts)
        ids = axIDs(m, theme: theme)
        XCTAssertTrue(ids.contains("kit.dialog.shortcuts-dialog"), "\(ids.sorted())")
        m.open(.whatsNew)
        ids = axIDs(m, theme: theme)
        XCTAssertTrue(ids.contains("kit.dialog.whats-new"))
        XCTAssertTrue(ids.contains("kit.button.whats-new-close"))
        m.open(.update)
        ids = axIDs(m, theme: theme)
        XCTAssertTrue(ids.contains("kit.dialog.update"))
        m.closeDialog()
        m.shortcuts.resetAll()
    }
}
