import AppKit
import OrreryFFI
import OrreryUI
import XCTest
@testable import AppShell

@MainActor
final class MenuSpecTests: XCTestCase {
    final class Sink: NSObject {
        @objc func run(_ sender: NSMenuItem) {}
    }

    let json = """
    {"menus":[
      {"id":"file","titleKey":"menu.file","entries":[
        {"kind":"item","commandId":"wsNew","titleKey":"menu.cmd.wsNew","shortcut":{"mods":["Mod"],"code":"KeyT"},"enabled":true,"check":null},
        {"kind":"separator"},
        {"kind":"item","commandId":"wsClose","titleKey":"menu.cmd.wsClose","shortcut":{"mods":["Shift","Mod"],"code":"KeyW"},"enabled":false,"check":null}]},
      {"id":"go","titleKey":"menu.go","entries":[
        {"kind":"item","commandId":"wsJumpSource","titleKey":"menu.cmd.wsJumpSource","shortcut":{"mods":[],"code":"F4"},"enabled":true,"check":null},
        {"kind":"item","commandId":"wsMru","titleKey":"menu.cmd.wsMru","shortcut":{"mods":["Ctrl"],"code":"Tab"},"enabled":true,"check":true}]}
    ]}
    """

    func built(_ text: String) -> [NSMenuItem] {
        let spec = MenuSpec.decode(text)
        XCTAssertNotNil(spec)
        return MenuSpecBuilder.build(spec ?? MenuSpec(menus: []), target: Sink(), action: #selector(Sink.run(_:)))
    }

    func testBuildsOneSubmenuPerSectionWithSeparators() {
        let menus = built(json)
        XCTAssertEqual(menus.count, 2)
        let file = menus[0].submenu
        XCTAssertEqual(file?.items.count, 3)
        XCTAssertTrue(file?.items[1].isSeparatorItem ?? false)
        XCTAssertEqual(file?.items[0].representedObject as? String, "wsNew")
    }

    func testChordBecomesKeyEquivalentAndMask() {
        let file = built(json)[0].submenu
        XCTAssertEqual(file?.items[0].keyEquivalent, "t")
        XCTAssertEqual(file?.items[0].keyEquivalentModifierMask, [.command])
        XCTAssertEqual(file?.items[2].keyEquivalentModifierMask, [.command, .shift])
        XCTAssertFalse(file?.items[2].isEnabled ?? true)
    }

    func testFunctionKeysTabAndCheckState() {
        let go = built(json)[1].submenu
        XCTAssertEqual(go?.items[0].keyEquivalent, String(UnicodeScalar(UInt32(NSF4FunctionKey))!))
        XCTAssertEqual(go?.items[0].keyEquivalentModifierMask, [])
        XCTAssertEqual(go?.items[1].keyEquivalent, "\t")
        XCTAssertEqual(go?.items[1].keyEquivalentModifierMask, [.control])
        XCTAssertEqual(go?.items[1].state, .on)
    }

    func testTitlesResolveInBothLanguages() {
        let saved = L.language
        defer { L.language = saved }
        for lang in [AppLanguage.en, .vi] {
            L.language = lang
            for menu in built(json) {
                XCTAssertFalse(menu.title.hasPrefix("menu."), "\(lang) \(menu.title)")
                for i in menu.submenu?.items ?? [] where !i.isSeparatorItem {
                    XCTAssertFalse(i.title.hasPrefix("menu."), "\(lang) \(i.title)")
                }
            }
        }
    }

    func testCoreSpecDecodesAndEveryTitleExistsInBothLanguages() {
        let spec = MenuSpec.decode(menuSpecJson(overridesJson: nil))
        XCTAssertNotNil(spec)
        let saved = L.language
        defer { L.language = saved }
        for lang in [AppLanguage.en, .vi] {
            L.language = lang
            for section in spec?.menus ?? [] {
                XCTAssertNotEqual(L.s(section.titleKey), section.titleKey, "\(lang) \(section.titleKey)")
                for case .item(let i) in section.entries {
                    XCTAssertNotEqual(L.s(i.titleKey), i.titleKey, "\(lang) \(i.titleKey)")
                    XCTAssertNotNil(KeyEquivalents.key(i.shortcut.code), i.shortcut.code)
                }
            }
        }
        XCTAssertTrue(spec?.commandIds.contains("wsNew") ?? false)
        XCTAssertFalse(spec?.commandIds.contains("wsDropTerm") ?? true)
    }

    func testRebindingFlowsThroughTheCore() {
        let spec = MenuSpec.decode(menuSpecJson(overridesJson: #"{"wsNotes":["Mod","Shift","N"]}"#))
        let item = spec?.menus.flatMap { $0.entries }.compactMap { e -> MenuItemSpec? in if case .item(let i) = e, i.commandId == "wsNotes" { i } else { nil } }.first
        XCTAssertEqual(item?.shortcut.code, "KeyN")
        XCTAssertEqual(item?.shortcut.mods, ["Shift", "Mod"])
    }
}
