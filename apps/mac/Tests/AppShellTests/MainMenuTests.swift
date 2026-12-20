import AppKit
import OrreryFFI
import OrreryUI
import Router
import XCTest
@testable import AppShell

@MainActor
final class MainMenuTests: XCTestCase {
    var performed: [CommandId] = []
    var modal = false
    var disabled: Set<String> = []
    var checks: [String: Bool] = [:]

    func makeController() -> MenuController {
        let router = CommandRouter(perform: { [unowned self] in performed.append($0) }, modalOpen: { [unowned self] in modal })
        let target = MenuTarget(router: router, state: { [unowned self] id in MenuItemState(enabled: !disabled.contains(id), check: checks[id]) })
        return MenuController(target: target, specJson: { menuSpecJson(overridesJson: nil) })
    }

    func allItems(_ menu: NSMenu) -> [NSMenuItem] {
        menu.items.flatMap { holder -> [NSMenuItem] in
            guard let sub = holder.submenu else { return [holder] }
            return allItems(sub)
        }
    }

    func testEveryCoreCommandHasAMenuItemInItsSection() {
        let spec = MenuSpec.decode(menuSpecJson(overridesJson: nil))!
        let menu = makeController().makeMenu()
        for section in spec.menus {
            let holder = menu.items.first { $0.submenu?.title == L.s(section.titleKey) }
            XCTAssertNotNil(holder, section.id)
            let ids = holder?.submenu?.items.compactMap { $0.representedObject as? String } ?? []
            for case .item(let i) in section.entries {
                XCTAssertTrue(ids.contains(i.commandId), "\(section.id) \(i.commandId)")
            }
        }
    }

    func testShortcutsMatchCoreChords() {
        let spec = MenuSpec.decode(menuSpecJson(overridesJson: nil))!
        let items = allItems(makeController().makeMenu())
        for case .item(let s) in spec.menus.flatMap({ $0.entries }) {
            let item = items.first { ($0.representedObject as? String) == s.commandId }
            XCTAssertEqual(item?.keyEquivalent, KeyEquivalents.key(s.shortcut.code), s.commandId)
            XCTAssertEqual(item?.keyEquivalentModifierMask.intersection([.command, .control, .option, .shift]), KeyEquivalents.mask(s.shortcut.mods), s.commandId)
        }
    }

    func testNoDuplicateKeyEquivalents() {
        var seen: [String: String] = [:]
        for item in allItems(makeController().makeMenu()) where !item.keyEquivalent.isEmpty {
            let sig = MainMenu.signature(item.keyEquivalent, item.keyEquivalentModifierMask)
            XCTAssertNil(seen[sig], "\(item.title) vs \(seen[sig] ?? "")")
            seen[sig] = item.title
        }
    }

    func testNoLeadingOrDoubleSeparators() {
        for holder in makeController().makeMenu().items {
            let items = holder.submenu?.items ?? []
            XCTAssertFalse(items.first?.isSeparatorItem ?? false, holder.title)
            XCTAssertFalse(items.last?.isSeparatorItem ?? false, holder.title)
            for (a, b) in zip(items, items.dropFirst()) { XCTAssertFalse(a.isSeparatorItem && b.isSeparatorItem, holder.title) }
        }
    }

    func testLocaleChangeRebuildsTitles() {
        let saved = L.language
        defer { L.language = saved }
        let c = makeController()
        L.language = .en
        let en = c.makeMenu().items.map(\.title)
        L.language = .vi
        let vi = c.makeMenu().items.map(\.title)
        XCTAssertEqual(en.count, vi.count)
        XCTAssertNotEqual(en, vi)
        let before = c.rebuilds
        c.install()
        XCTAssertEqual(c.rebuilds, before + 1)
        XCTAssertEqual(NSApp.mainMenu?.items.map(\.title), vi)
        let newItem = allItems(NSApp.mainMenu!).first { ($0.representedObject as? String) == "wsNew" }
        XCTAssertEqual(newItem?.title, L.s("menu.cmd.wsNew"))
    }

    func testEnabledAndCheckFollowState() {
        let c = makeController()
        let menu = c.makeMenu()
        let items = allItems(menu)
        func item(_ id: String) -> NSMenuItem { items.first { ($0.representedObject as? String) == id }! }
        XCTAssertTrue(c.target.validateMenuItem(item("wsReopen")))
        disabled = ["wsReopen"]
        checks = ["wsFocusMode": true]
        XCTAssertFalse(c.target.validateMenuItem(item("wsReopen")))
        XCTAssertTrue(c.target.validateMenuItem(item("wsFocusMode")))
        XCTAssertEqual(item("wsFocusMode").state, .on)
        checks = ["wsFocusMode": false]
        _ = c.target.validateMenuItem(item("wsFocusMode"))
        XCTAssertEqual(item("wsFocusMode").state, .off)
    }

    func testPaletteHasGoMenuItem() {
        let menu = makeController().makeMenu()
        let go = menu.items.first { $0.submenu?.title == L.s("menu.go") }?.submenu
        let ids = go?.items.compactMap { $0.representedObject as? String } ?? []
        XCTAssertTrue(ids.contains("palette"))
    }

    func testUnmappedCoreCommandIsDisabled() {
        let c = makeController()
        let items = allItems(c.makeMenu())
        let find = items.first { ($0.representedObject as? String) == "wsFind" }
        XCTAssertNotNil(find)
        XCTAssertFalse(c.target.validateMenuItem(find!))
    }

    func testRouterDispatchAndModalGate() {
        let c = makeController()
        XCTAssertTrue(c.target.router.dispatch("wsNew"))
        XCTAssertTrue(c.target.router.dispatch("settings"))
        XCTAssertTrue(c.target.router.dispatch("orbit"))
        XCTAssertFalse(c.target.router.dispatch("wsFind"))
        XCTAssertEqual(performed, [.newShell, .settings, .orbit])
        modal = true
        XCTAssertFalse(c.target.router.dispatch("wsClose"))
        XCTAssertTrue(c.target.router.dispatch("settings"))
        XCTAssertEqual(performed.last, .settings)
    }

    func testMenuItemActionRunsRouter() {
        let c = makeController()
        let item = allItems(c.makeMenu()).first { ($0.representedObject as? String) == "wsSplitRight" }!
        c.target.run(item)
        XCTAssertEqual(performed, [.splitRight])
    }

    func testSystemMenusKeepResponderChainItems() {
        let menu = makeController().makeMenu()
        let edit = menu.items.first { $0.submenu?.title == L.s("menu.edit") }?.submenu
        XCTAssertNotNil(edit?.items.first { $0.action == #selector(NSText.copy(_:)) })
        XCTAssertNotNil(edit?.items.first { $0.action == #selector(NSText.paste(_:)) })
        XCTAssertNotNil(menu.items.last?.submenu)
    }
}
