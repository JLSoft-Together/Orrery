import AppKit
import FeatureSettings
import OrreryBridge
import OrreryFFI
import OrreryUI
import Router
import XCTest
@testable import AppShell

@MainActor
final class MenuShortcutsTests: XCTestCase {
    func testRebindMovesMenuKeyAndRebuildsOnChange() {
        let d = UserDefaults.standard
        d.removeObject(forKey: "ccm.shortcuts")
        defer { d.removeObject(forKey: "ccm.shortcuts"); NotificationCenter.default.post(name: ShortcutsBridge.changed, object: nil) }
        let router = CommandRouter(perform: { _ in })
        let c = MenuController(target: MenuTarget(router: router), specJson: { menuSpecJson(overridesJson: ShortcutsBridge.stored()) })
        c.install()
        func notes() -> NSMenuItem? {
            c.makeMenu().items.flatMap { $0.submenu?.items ?? [] }.first { ($0.representedObject as? String) == "wsNotes" }
        }
        let before = notes()?.keyEquivalentModifierMask
        let n = c.rebuilds
        ShortcutsBridge.save(ShortcutsBridge.set(nil, id: "wsNotes", keys: ["Mod", "Shift", "N"]).overridesJson)
        XCTAssertEqual(c.rebuilds, n + 1)
        let after = notes()
        XCTAssertEqual(after?.keyEquivalent, "n")
        XCTAssertEqual(after?.keyEquivalentModifierMask, [.shift, .command])
        XCTAssertEqual(before, [.control, .option])
    }

    func testHelpMenuListsShortcutsWhatsNewAndUpdateDialogs() {
        let router = CommandRouter(perform: { _ in })
        var opened: [SettingsDialog] = []
        let target = MenuTarget(router: router, dialog: { opened.append($0) })
        let menu = MainMenu.build(spec: MenuSpec.decode(menuSpecJson(overridesJson: nil))!, target: target)
        let help = menu.items.last?.submenu
        let items = help?.items.filter { ($0.representedObject as? String) != nil } ?? []
        XCTAssertEqual(items.compactMap { $0.representedObject as? String }, ["shortcuts", "whatsNew", "update"])
        for i in items { target.showDialog(i) }
        XCTAssertEqual(opened, [.shortcuts, .whatsNew, .update])
        XCTAssertEqual(items.first?.title, L.s("keys.title"))
    }

    func testKeyRouterUsesMatchedCommandAndSkipsReboundDefault() {
        let cmdT = Shortcut("t", .command)
        XCTAssertEqual(KeyRouter.decide(cmdT, keyCode: 17, ctx: KeyContext(), menuChords: []), .command(.newShell))
        XCTAssertEqual(KeyRouter.decide(cmdT, keyCode: 17, ctx: KeyContext(), menuChords: [], rebound: [.newShell]), .pass)
        let moved = Shortcut("n", [.command, .shift])
        XCTAssertEqual(KeyRouter.decide(moved, keyCode: 45, ctx: KeyContext(), menuChords: [], matched: .newShell), .command(.newShell))
        XCTAssertEqual(KeyRouter.decide(moved, keyCode: 45, ctx: KeyContext(), menuChords: [moved], matched: .newShell), .pass)
        XCTAssertEqual(KeyRouter.decide(moved, keyCode: 45, ctx: KeyContext(modalOpen: true), menuChords: [], matched: .newShell), .pass)
    }

    func testReboundCommandsMapOverriddenWorkspaceIds() {
        XCTAssertTrue(KeyMonitor.reboundCommands(nil).isEmpty)
        let json = ShortcutsBridge.set(nil, id: "wsNew", keys: ["Mod", "Shift", "N"]).overridesJson
        XCTAssertEqual(KeyMonitor.reboundCommands(json), [.newShell])
    }
}
