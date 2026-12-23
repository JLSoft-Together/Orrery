import XCTest
import SwiftUI
import AppKit
import OrreryBridge
import OrreryUI
@testable import FeatureSettings

@MainActor
final class SettingsPrefsTests: XCTestCase {
    private func defaults() -> UserDefaults { UserDefaults(suiteName: "sprefs-\(UUID().uuidString)")! }

    private func model(_ d: UserDefaults) -> SettingsModel {
        SettingsModel(theme: ThemeStore(defaults: d), defaults: d)
    }

    func testDefsMatchWin() {
        XCTAssertEqual(PrefDefs.all.count, 52)
        XCTAssertEqual(Set(PrefDefs.all.map(\.id)).count, 52)
        XCTAssertEqual(Set(PrefDefs.all.map(\.key)).count, 52)
        XCTAssertTrue(PrefDefs.all.allSatisfy { $0.key.hasPrefix("ccm.") })
        XCTAssertEqual(PrefDefs.def("tips")?.key, "ccm.tips")
        XCTAssertEqual(PrefDefs.def("restore")?.key, "ccm.workspace.restoreMode")
        XCTAssertEqual(PrefDefs.def("quietFrom")?.kind, .time("22:00"))
        XCTAssertNil(PrefDefs.def("office"))
        XCTAssertNil(PrefDefs.def("uiGeneration"))
    }

    func testDefaultsMatchWeb() {
        let s = SettingsPrefStore(defaults: defaults())
        for d in PrefDefs.all {
            switch d.kind {
            case .flag(let v): XCTAssertEqual(s.flag(d.id), v, d.id)
            case .choice(_, let v): XCTAssertEqual(s.choice(d.id), v, d.id)
            case .count(_, let v): XCTAssertEqual(s.count(d.id), v, d.id)
            case .time(let v): XCTAssertEqual(s.time(d.id), v, d.id)
            }
        }
    }

    func testEveryPrefRoundTripsThroughDefaults() {
        let d = defaults()
        let s = SettingsPrefStore(defaults: d)
        var expected: [String: String] = [:]
        for def in PrefDefs.all {
            switch def.kind {
            case .flag(let v):
                s.setFlag(def.id, !v)
                expected[def.id] = String(!v)
            case .choice(let list, let v):
                let next = list.first { $0 != v }!
                s.setChoice(def.id, next)
                expected[def.id] = next
            case .count(let list, let v):
                let next = list.first { $0 != v }!
                s.setCount(def.id, next)
                expected[def.id] = String(next)
            case .time(let v):
                let next = PrefDefs.shiftTime(v, by: PrefDefs.timeStepMinutes)
                s.setTime(def.id, next)
                expected[def.id] = next
            }
        }
        let again = SettingsPrefStore(defaults: d)
        for def in PrefDefs.all {
            let got: String
            switch def.kind {
            case .flag: got = String(again.flag(def.id))
            case .choice: got = again.choice(def.id)
            case .count: got = String(again.count(def.id))
            case .time: got = again.time(def.id)
            }
            XCTAssertEqual(got, expected[def.id], def.id)
        }
    }

    func testStoredAsStringsUnderCcmKeys() {
        let d = defaults()
        let s = SettingsPrefStore(defaults: d)
        s.setFlag("minimap", false)
        s.setChoice("autoSave", "afterDelay")
        s.setCount("autoSaveDelay", 2000)
        s.setTime("quietFrom", "21:30")
        XCTAssertEqual(d.string(forKey: "ccm.minimap"), "0")
        XCTAssertEqual(d.string(forKey: "ccm.autoSave"), "afterDelay")
        XCTAssertEqual(d.string(forKey: "ccm.autoSaveDelay"), "2000")
        XCTAssertEqual(d.string(forKey: "ccm.quiet.from"), "21:30")
    }

    func testNotifyAndClashShareLegacyBoolKeys() {
        let d = defaults()
        let m = model(d)
        m.notifications = false
        XCTAssertFalse(m.prefs.flag("notifyEnable"))
        m.prefs.setFlag("clash", false)
        XCTAssertEqual(d.object(forKey: SettingsPrefs.clashToast) as? Bool, false)
        XCTAssertFalse(model(d).clashToast)
    }

    func testInvalidValuesAreDroppedAndSettersIgnored() {
        let d = defaults()
        d.set("maybe", forKey: "ccm.minimap")
        d.set("nope", forKey: "ccm.autoSave")
        d.set("999", forKey: "ccm.idleMinutes")
        d.set("25:99", forKey: "ccm.quiet.to")
        d.set("x", forKey: "ccm.unknown")
        let s = SettingsPrefStore(defaults: d)
        XCTAssertNil(d.object(forKey: "ccm.minimap"))
        XCTAssertNil(d.object(forKey: "ccm.autoSave"))
        XCTAssertNil(d.object(forKey: "ccm.idleMinutes"))
        XCTAssertNil(d.object(forKey: "ccm.quiet.to"))
        XCTAssertEqual(s.count("idle"), 60)
        XCTAssertEqual(s.time("quietTo"), "07:00")
        s.setChoice("autoSave", "bogus")
        s.setCount("budget", 7)
        s.setTime("quietFrom", "24:00")
        s.setFlag("restore", true)
        XCTAssertEqual(s.choice("autoSave"), "off")
        XCTAssertEqual(s.count("budget"), 0)
        XCTAssertEqual(s.time("quietFrom"), "22:00")
        XCTAssertNil(d.object(forKey: "ccm.workspace.restoreMode"))
    }

    func testTimeShiftWrapsAt24h() {
        XCTAssertEqual(PrefDefs.shiftTime("23:45", by: 30), "00:15")
        XCTAssertEqual(PrefDefs.shiftTime("00:10", by: -30), "23:40")
        XCTAssertTrue(PrefDefs.isHM("07:00"))
        XCTAssertFalse(PrefDefs.isHM("7:00"))
    }

    func testNotifyKindsExistInDefs() {
        XCTAssertEqual(PrefDefs.notifyKinds.count, 10)
        for row in PrefDefs.notifyKinds {
            XCTAssertNotNil(PrefDefs.def(row.toast))
            if let app = row.app { XCTAssertNotNil(PrefDefs.def(app)) }
        }
        XCTAssertEqual(PrefDefs.notifyKinds.filter { $0.app != nil }.count, 6)
    }

    func testEveryLabelKeyIsTranslated() {
        let keys = PrefDefs.all.flatMap { [$0.label, $0.hint].compactMap { $0 } }.filter { !$0.isEmpty }
        for key in keys {
            XCTAssertNotEqual(L.s(key), key, key)
        }
        for kind in PrefDefs.notifyKinds {
            XCTAssertNotEqual(L.s("settingsV79.events.\(kind.kind)"), "settingsV79.events.\(kind.kind)")
            XCTAssertNotEqual(L.s("settings.toastKind.\(kind.kind)"), "settings.toastKind.\(kind.kind)")
        }
        for mode in PrefDefs.restoreModes { XCTAssertNotEqual(L.s("wsRestore.modes.\(mode)"), "wsRestore.modes.\(mode)") }
        for mode in PrefDefs.autoSaveModes { XCTAssertNotEqual(L.s("settings.autoSaveMode.\(mode)"), "settings.autoSaveMode.\(mode)") }
    }

    func testFieldIdsUsePrefKey() {
        XCTAssertEqual(PrefDefs.def("minimap")?.fieldID, "settings.field.ccm.minimap")
        XCTAssertEqual(KitID.make("switch", PrefDefs.def("minimap")!.fieldID), "kit.switch.settings.field.ccm.minimap")
        XCTAssertEqual(KitID.part("segmented", PrefDefs.def("autoSave")!.fieldID, "afterDelay"), "kit.segmented.settings.field.ccm.autoSave.afterDelay")
    }

    func testLabelsFormat() {
        XCTAssertEqual(PrefLabels.minutes(0), L.s("control.off"))
        XCTAssertEqual(PrefLabels.minutes(15), L.f("set.minutes", 15))
        XCTAssertEqual(PrefLabels.minutes(120), L.f("resources.hours", 2))
        XCTAssertTrue(PrefLabels.millis(500).contains("0.5"))
        XCTAssertTrue(PrefLabels.millis(2000).contains("2"))
        XCTAssertTrue(PrefLabels.seconds(30).contains("30"))
        XCTAssertEqual(PrefLabels.dollars(5), "$5")
        XCTAssertTrue(PrefLabels.tokens(500_000).hasPrefix("500"))
    }

    func testSearchIndexCoversPrefsWithoutDuplicates() {
        let ids = SettingsRegistry.index.map(\.id)
        XCTAssertEqual(Set(ids).count, ids.count)
        XCTAssertEqual(SettingsRegistry.index.first { $0.id == "minimap" }?.page, .terminal)
        XCTAssertEqual(SettingsRegistry.index.first { $0.id == "quiet" }?.page, .notify)
        XCTAssertEqual(SettingsRegistry.index.first { $0.id == "keyHints" }?.page, .shortcuts)
        XCTAssertEqual(SettingsRegistry.index.first { $0.id == "bugReportNudge" }?.page, .general)
        XCTAssertFalse(ids.contains("office"))
        XCTAssertFalse(ids.contains("uiGeneration"))
    }

    private func axIDs(_ page: SettingsPage, _ m: SettingsModel, tab: String = "") throws -> Set<String> {
        NSApplication.shared.accessibilitySetValue(true, forAttribute: NSAccessibility.Attribute(rawValue: "AXEnhancedUserInterface"))
        m.page = page
        m.setTab(tab)
        let theme = ThemeStore(defaults: defaults())
        let host = NSHostingView(rootView: SettingsView(model: m).environment(theme).frame(width: 900, height: 5000))
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 900, height: 5000), styleMask: [.titled], backing: .buffered, defer: false)
        window.contentView = host
        host.frame = NSRect(x: 0, y: 0, width: 900, height: 5000)
        window.orderFront(nil)
        for _ in 0..<12 {
            host.layoutSubtreeIfNeeded()
            RunLoop.main.run(until: Date().addingTimeInterval(0.05))
        }
        var out = Set<String>()
        func walk(_ any: Any, _ depth: Int) {
            guard depth < 60 else { return }
            guard let obj = any as? NSObject else { return }
            if obj.responds(to: NSSelectorFromString("accessibilityIdentifier")), let id = obj.value(forKey: "accessibilityIdentifier") as? String, !id.isEmpty { out.insert(id) }
            if obj.responds(to: NSSelectorFromString("accessibilityChildren")), let kids = obj.value(forKey: "accessibilityChildren") as? [Any] {
                for k in kids { walk(k, depth + 1) }
            }
        }
        walk(host, 0)
        window.orderOut(nil)
        return out
    }

    func testPagesExposeFieldIds() throws {
        let m = model(defaults())
        m.toggleAdvanced(.general)
        let general = try axIDs(.general, m)
        try XCTSkipIf(general.isEmpty, "no accessibility tree in this session")
        XCTAssertTrue(general.contains("kit.switch.settings.field.ccm.bugReport.nudge"), "\(general.sorted())")
        XCTAssertTrue(general.contains("kit.segmented.settings.field.ccm.workspace.restoreMode.ask"))
        let terminal = try axIDs(.terminal, m)
        XCTAssertTrue(terminal.contains("kit.switch.settings.field.ccm.minimap"), "\(terminal.sorted())")
        XCTAssertTrue(terminal.contains("kit.segmented.settings.field.ccm.autoSave.afterDelay"))
        XCTAssertTrue(terminal.contains("kit.switch.settings.field.ccm.shellDone"))
        XCTAssertTrue(terminal.contains("kit.segmented.settings.field.ccm.shellDoneSeconds.10"))
        let agents = try axIDs(.agents, m, tab: "session")
        XCTAssertTrue(agents.contains("kit.switch.settings.field.ccm.agentShim"))
        XCTAssertTrue(agents.contains("kit.switch.settings.field.ccm.secretGuard"), "\(agents.sorted())")
        let notify = try axIDs(.notify, m, tab: "events")
        let quietTab = try axIDs(.notify, m, tab: "quiet")
        let remind = try axIDs(.notify, m, tab: "remind")
        XCTAssertTrue(notify.contains("kit.switch.settings.field.ccm.sound"), "\(notify.sorted())")
        XCTAssertTrue(quietTab.contains("kit.button.settings.field.ccm.quiet.from.down"))
        XCTAssertTrue(notify.contains("kit.checkbox.settings.field.ccm.toast.kind.waiting"))
        XCTAssertTrue(notify.contains("kit.checkbox.settings.field.ccm.notify.waiting"))
        for kind in ["stuck", "loop", "context", "limit"] {
            XCTAssertTrue(notify.contains("kit.checkbox.settings.field.ccm.notify.\(kind)"), kind)
        }
        XCTAssertTrue(remind.contains("kit.segmented.settings.field.ccm.contextWarn.500000"))
        XCTAssertTrue(remind.contains("kit.segmented.settings.field.ccm.budget.10"))
        let shortcuts = try axIDs(.shortcuts, m)
        XCTAssertTrue(shortcuts.contains("kit.switch.settings.field.ccm.keyHints"), "\(shortcuts.sorted())")
    }

    @MainActor
    func testCoreSwitchesAreSentOnAttachAndOnlyWhenOneChanges() throws {
        final class Port: AppFlagsPort, @unchecked Sendable {
            var got: [[String: Bool]] = []
            func save(_ flags: [String: Bool]) { got.append(flags) }
        }
        let suite = "core-flags-\(UUID().uuidString)"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: suite))
        defer { defaults.removePersistentDomain(forName: suite) }
        let store = SettingsPrefStore(defaults: defaults)
        store.setFlag("secretGuard", false)
        let port = Port()
        store.attachCore(port)
        XCTAssertEqual(port.got.count, 1)
        XCTAssertEqual(port.got[0].count, 15)
        XCTAssertNotNil(port.got[0]["ccm.notify.waiting"])
        XCTAssertNotNil(port.got[0]["ccm.notify.done"])
        for key in ["ccm.notify.stuck", "ccm.notify.loop", "ccm.notify.context", "ccm.notify.limit", "ccm.agentShim"] {
            XCTAssertEqual(port.got[0][key], true, key)
        }
        XCTAssertEqual(port.got[0]["ccm.secretGuard"], false)
        XCTAssertEqual(port.got[0]["ccm.clickMenu"], true)
        store.setFlag("clash", false)
        XCTAssertEqual(port.got.count, 1)
        store.setFlag("clickMenu", false)
        XCTAssertEqual(port.got.count, 2)
        XCTAssertEqual(port.got[1]["ccm.clickMenu"], false)
        store.setFlag("notifyStuck", false)
        store.setFlag("agentShim", false)
        XCTAssertEqual(port.got.last?["ccm.notify.stuck"], false)
        XCTAssertEqual(port.got.last?["ccm.agentShim"], false)
    }
}
