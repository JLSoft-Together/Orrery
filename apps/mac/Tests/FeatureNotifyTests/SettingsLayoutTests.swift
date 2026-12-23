import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureSettings

@MainActor
final class SettingsLayoutTests: XCTestCase {
    private func model() -> SettingsModel {
        let d = UserDefaults(suiteName: "sl-\(UUID().uuidString)")!
        return SettingsModel(theme: ThemeStore(defaults: d), defaults: d)
    }

    private let keyOnly: (String) -> String = { $0 }

    func testEveryPageHasEntriesAndIdsAreUnique() {
        let ids = SettingsRegistry.index.map(\.id)
        XCTAssertEqual(Set(ids).count, ids.count)
        for p in SettingsPage.allCases {
            XCTAssertFalse(SettingsRegistry.index.filter { $0.page == p }.isEmpty, p.id)
        }
        XCTAssertTrue(SettingsRegistry.advancedIds(.shortcuts).isEmpty)
        XCTAssertEqual(Set(SettingsRegistry.advancedIds(.appearance)), ["motion", "clearTerm", "stars", "starsPanels", "footerSys"])
        XCTAssertEqual(SettingsRegistry.advancedIds(.connect), ["devices", "deviceAgentInput", "github"])
    }

    func testNoSettingListedTwice() {
        let labels = SettingsRegistry.index.map(\.labelKey)
        XCTAssertEqual(Set(labels).count, labels.count)
        let prefs = SettingsRegistry.index.compactMap { PrefDefs.def($0.id)?.key }
        XCTAssertEqual(Set(prefs).count, prefs.count)
    }

    func testAllKeysExistInEnglishAndVietnamese() {
        var keys: [String] = SettingsPage.allCases.flatMap { [$0.titleKey, $0.detailKey] }
        keys += SettingsRegistry.index.flatMap { [$0.labelKey, $0.detailKey, $0.longKey].compactMap { $0 } }
        keys += ["settings.back", "set2.advanced", "set2.advancedCount", "set2.expanded", "set2.collapsed", "set2.search.emptyTitle", "set2.search.emptyBody", "set2.search.clear",
                 "set2.group.sessions", "set2.group.remote", "set2.group.android", "set2.group.size", "set2.group.reminders", "set2.group.rebind"]
        for k in keys {
            XCTAssertNotEqual(L.s(k, in: .en), k, "en \(k)")
            XCTAssertNotEqual(L.s(k, in: .vi), k, "vi \(k)")
        }
    }

    func testVietnameseUiTextHasNoEmDashOrMiddleDot() {
        for e in SettingsRegistry.index {
            for k in [e.labelKey, e.detailKey].compactMap({ $0 }) where k.hasPrefix("set2.") {
                let v = L.s(k, in: .vi)
                XCTAssertFalse(v.contains("\u{2014}") || v.contains("\u{00B7}"), k)
            }
        }
    }

    func testSearchMatchesLabelInBothLanguages() {
        let en = SettingsRegistry.search("open at login", label: keyOnly).map(\.id)
        let vi = SettingsRegistry.search("mở cùng hệ điều hành", label: keyOnly).map(\.id)
        let folded = SettingsRegistry.search("mo cung he dieu hanh", label: keyOnly).map(\.id)
        XCTAssertEqual(en.first, "loginItem")
        XCTAssertEqual(vi.first, "loginItem")
        XCTAssertEqual(vi, folded)
    }

    func testSearchMatchesDescriptionInBothLanguages() {
        XCTAssertTrue(SettingsRegistry.search("sign in", label: keyOnly).map(\.id).contains("loginItem"))
        XCTAssertTrue(SettingsRegistry.search("đăng nhập máy", label: keyOnly).map(\.id).contains("loginItem"))
        XCTAssertTrue(SettingsRegistry.search("soát secret", label: keyOnly).map(\.id).contains("secretGuard"))
        XCTAssertTrue(SettingsRegistry.search("secrets before commit", label: keyOnly).map(\.id).contains("secretGuard"))
    }

    func testLabelHitsRankBeforeDescriptionHits() {
        let hits = SettingsRegistry.search("terminal", label: keyOnly).map(\.id)
        XCTAssertFalse(hits.isEmpty)
        let firstLabel = hits.firstIndex { id in
            let e = SettingsRegistry.entry(id)!
            return SettingsRegistry.fold(SettingsRegistry.bilingual(e.labelKey)).contains("terminal")
        }
        XCTAssertEqual(firstLabel, 0)
    }

    func testEmptyQueryAndNoMatch() {
        let m = model()
        m.query = "   "
        XCTAssertTrue(m.trimmedQuery.isEmpty)
        XCTAssertTrue(m.hits.isEmpty)
        m.query = "zzzzqqqq"
        XCTAssertTrue(m.hits.isEmpty)
        XCTAssertTrue(m.hitCounts.isEmpty)
        m.query = "telegram"
        XCTAssertEqual(m.hitCounts[.connect] ?? 0, m.hits.filter { $0.page == .connect }.count)
        XCTAssertGreaterThan(m.hitCounts[.connect] ?? 0, 0)
    }

    func testJumpToAdvancedEntryOpensAdvanced() {
        let m = model()
        XCTAssertFalse(m.isAdvancedOpen(.agents))
        m.jump(SettingsRegistry.entry("dim")!)
        XCTAssertEqual(m.page, .agents)
        XCTAssertTrue(m.isAdvancedOpen(.agents))
        m.jump(SettingsRegistry.entry("clickMenu")!)
        XCTAssertTrue(m.isAdvancedOpen(.agents))
        m.toggleAdvanced(.agents)
        XCTAssertFalse(m.isAdvancedOpen(.agents))
    }

    func testNavigateDeepLinkOldIds() {
        let m = model()
        XCTAssertTrue(m.navigate(to: "telegram"))
        XCTAssertEqual(m.page, .connect)
        XCTAssertEqual(m.flash, "telegram")
        XCTAssertTrue(m.navigate(to: "integrations"))
        XCTAssertEqual(m.page, .connect)
        XCTAssertTrue(m.navigate(to: "data"))
        XCTAssertEqual(m.page, .about)
        XCTAssertTrue(m.navigate(to: "workspace"))
        XCTAssertEqual(m.page, .agents)
        XCTAssertTrue(m.navigate(to: "github"))
        XCTAssertEqual(m.page, .connect)
        XCTAssertTrue(m.isAdvancedOpen(.connect))
        XCTAssertTrue(m.navigate(to: "help"))
        XCTAssertEqual(m.page, .about)
        XCTAssertFalse(m.navigate(to: "nope"))
        XCTAssertEqual(m.page, .about)
    }

    func testNavigateToGatedEntryFallsBackToPage() {
        let d = UserDefaults(suiteName: "sl-\(UUID().uuidString)")!
        let m = SettingsModel(theme: ThemeStore(defaults: d), env: SettingsEnv(remote: false, devices: false), defaults: d)
        XCTAssertTrue(m.navigate(to: "remote"))
        XCTAssertEqual(m.page, .connect)
        XCTAssertNil(m.flash)
    }

    func testChannelsPerNewPage() {
        XCTAssertEqual(SettingsChannelStore.channels(for: .agents), ["ccm:accounts-list", "ccm:statusline-state", "ccm:hooks-state"])
        XCTAssertTrue(SettingsChannelStore.channels(for: .connect).contains("ccm:remote-status"))
        XCTAssertTrue(SettingsChannelStore.channels(for: .connect).contains("ccm:telegram-state"))
        XCTAssertEqual(SettingsChannelStore.channels(for: .about), ["ccm:capture-get", "ccm:agentdata-state", "ccm:full-access"])
        XCTAssertTrue(SettingsChannelStore.channels(for: .notify).isEmpty)
    }
}
