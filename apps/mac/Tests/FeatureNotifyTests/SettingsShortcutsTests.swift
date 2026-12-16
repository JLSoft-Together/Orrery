import XCTest
import OrreryBridge
@testable import OrreryUI
@testable import FeatureSettings

@MainActor
final class SettingsShortcutsTests: XCTestCase {
    private func defaults() -> UserDefaults { UserDefaults(suiteName: "sk-\(UUID().uuidString)")! }

    func testRowsAndGroupsFollowCore() {
        let m = ShortcutsModel(defaults: defaults())
        XCTAssertFalse(m.rows.isEmpty)
        XCTAssertTrue(m.rows.contains { $0.id == "wsNew" && $0.display == ["⌘", "T"] })
        XCTAssertEqual(m.groups.map(\.id), ["panels", "map", "workspace", "view", "help"])
        XCTAssertFalse(m.anyChanged)
    }

    func testRebindPersistsToCcmShortcutsAndPostsChange() {
        let d = defaults()
        let m = ShortcutsModel(defaults: d)
        let note = expectation(forNotification: ShortcutsBridge.changed, object: nil)
        XCTAssertTrue(m.apply("wsNotes", keys: ["Mod", "Shift", "N"]))
        wait(for: [note], timeout: 1)
        XCTAssertTrue(m.anyChanged)
        XCTAssertEqual(m.rows.first { $0.id == "wsNotes" }?.display, ["⇧", "⌘", "N"])
        XCTAssertEqual(m.rows.first { $0.id == "wsNotes" }?.overridden, true)
        XCTAssertNotNil(d.string(forKey: "ccm.shortcuts"))
        XCTAssertEqual(ShortcutsModel(defaults: d).rows.first { $0.id == "wsNotes" }?.overridden, true)
        m.reset("wsNotes")
        XCTAssertNil(d.string(forKey: "ccm.shortcuts"))
    }

    func testConflictAndReservedKeepOldBindingAndExplain() {
        let m = ShortcutsModel(defaults: defaults())
        XCTAssertFalse(m.apply("wsNotes", keys: ["Mod", "T"]))
        XCTAssertEqual(m.notice?.id, "wsNotes")
        XCTAssertTrue(m.notice?.text.contains(ShortcutsModel.name("wsNew")) == true)
        XCTAssertFalse(m.apply("wsNotes", keys: ["Mod", "C"]))
        XCTAssertEqual(m.notice?.text, L.s("shortcutsV109.reason.system"))
        XCTAssertFalse(m.apply("wsNotes", keys: ["K"]))
        XCTAssertEqual(m.notice?.text, L.s("shortcutsV109.reason.noModifier"))
        XCTAssertFalse(m.anyChanged)
    }

    func testCaptureMapsMacKeyCodesAndEscCancels() {
        let m = ShortcutsModel(defaults: defaults())
        m.start("wsNotes")
        m.capture("wsNotes", keyCode: 53, mods: [])
        XCTAssertNil(m.recording)
        m.start("wsNotes")
        m.capture("wsNotes", keyCode: 45, mods: [.command, .shift])
        XCTAssertNil(m.recording)
        XCTAssertEqual(m.rows.first { $0.id == "wsNotes" }?.keys, ["Shift", "Mod", "N"])
        m.start("wsClose")
        m.capture("wsClose", keyCode: 55, mods: [.command])
        XCTAssertEqual(m.recording, "wsClose")
    }

    func testResetAllClearsEveryOverride() {
        let m = ShortcutsModel(defaults: defaults())
        _ = m.apply("wsNotes", keys: ["Mod", "Shift", "N"])
        _ = m.apply("wsFocusMode", keys: ["Mod", "Shift", "M"])
        XCTAssertEqual(m.rows.filter(\.overridden).count, 2)
        m.resetAll()
        XCTAssertFalse(m.anyChanged)
        XCTAssertTrue(m.rows.filter(\.overridden).isEmpty)
    }

    func testMatchHonoursOverridesAndWrapIndexComesFromCore() {
        XCTAssertEqual(ShortcutsBridge.match(nil, keyCode: 40, mods: [.command])?.id, "palette")
        let json = ShortcutsBridge.set(nil, id: "wsNotes", keys: ["Mod", "Shift", "N"]).overridesJson
        XCTAssertEqual(ShortcutsBridge.match(json, keyCode: 45, mods: [.command, .shift])?.id, "wsNotes")
        XCTAssertNil(ShortcutsBridge.match(json, keyCode: 45, mods: [.control, .option]))
        XCTAssertEqual(FocusWrap.index(at: 3, step: 1, count: 4), 0)
        XCTAssertEqual(SelectModel.wrap(0, -1, 4), 3)
    }

    func testDialogStringsAndNamesExist() {
        let m = ShortcutsModel(defaults: defaults())
        for lang in [AppLanguage.en, .vi] {
            L.language = lang
            for r in m.rows { XCTAssertNotEqual(ShortcutsModel.name(r.id), r.id, "\(lang) \(r.id)") }
            for g in m.groups { XCTAssertNotEqual(L.s("keys.group.\(g.id)"), "keys.group.\(g.id)") }
            for r in ["conflict", "incomplete", "noModifier", "system", "terminal"] { XCTAssertNotEqual(L.s("shortcutsV109.reason.\(r)"), "shortcutsV109.reason.\(r)") }
        }
        L.language = .system
    }
}
