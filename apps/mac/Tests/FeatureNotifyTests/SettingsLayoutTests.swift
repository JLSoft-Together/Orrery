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
        for p in SettingsPage.allCases where !p.tabs.isEmpty || p == .devices {
            XCTAssertTrue(SettingsRegistry.advancedIds(p).isEmpty, p.id)
        }
        XCTAssertEqual(SettingsRegistry.advancedIds(.general), ["tips", "bugReportNudge"])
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
                 "set2.group.sessions", "set2.group.remote", "set2.group.android", "set2.group.size", "set2.group.reminders", "set2.group.rebind", "k1.tele.needBot"]
        keys += SettingsNavGroup.all.map(\.titleKey)
        keys += SettingsPage.allCases.flatMap { $0.tabs.map(\.titleKey) }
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
        XCTAssertEqual(m.hitCounts[.telegram] ?? 0, m.hits.filter { $0.page == .telegram }.count)
        XCTAssertGreaterThan(m.hitCounts[.telegram] ?? 0, 0)
    }

    func testJumpToAdvancedEntryOpensAdvanced() {
        let m = model()
        XCTAssertFalse(m.isAdvancedOpen(.general))
        m.jump(SettingsRegistry.entry("tips")!)
        XCTAssertEqual(m.page, .general)
        XCTAssertTrue(m.isAdvancedOpen(.general))
        m.jump(SettingsRegistry.entry("language")!)
        XCTAssertTrue(m.isAdvancedOpen(.general))
        m.toggleAdvanced(.general)
        XCTAssertFalse(m.isAdvancedOpen(.general))
    }

    func testNavigateDeepLinkOldIds() {
        let m = model()
        let cases: [(String, SettingsPage, String)] = [
            ("telegram", .telegram, "bot"), ("integrations", .agents, "session"), ("data", .about, ""),
            ("workspace", .agents, "session"), ("github", .agents, "accounts"), ("accounts", .agents, "accounts"),
            ("remoteLog", .remote, "security"), ("budget", .notify, "remind"), ("connect", .remote, "phones"),
            ("phone", .notify, "push"), ("hooks", .agents, "hooks"), ("help", .about, ""),
        ]
        for (raw, page, tab) in cases {
            XCTAssertTrue(m.navigate(to: raw), raw)
            XCTAssertEqual(m.page, page, raw)
            XCTAssertEqual(m.tab, tab, raw)
        }
        XCTAssertFalse(m.navigate(to: "nope"))
        XCTAssertEqual(m.page, .about)
    }

    func testNavigateToGatedEntryFallsBackToPage() {
        let d = UserDefaults(suiteName: "sl-\(UUID().uuidString)")!
        let m = SettingsModel(theme: ThemeStore(defaults: d), env: SettingsEnv(remote: false, devices: false), defaults: d)
        XCTAssertTrue(m.navigate(to: "remote"))
        XCTAssertEqual(m.page, .remote)
        XCTAssertNil(m.flash)
    }

    func testChannelsPerNewPage() {
        XCTAssertEqual(SettingsChannelStore.channels(for: .agents), ["ccm:accounts-list", "ccm:gh-accounts", "ccm:statusline-state", "ccm:hooks-state"])
        XCTAssertTrue(SettingsChannelStore.channels(for: .remote).contains("ccm:remote-status"))
        XCTAssertFalse(SettingsChannelStore.channels(for: .remote).contains("ccm:telegram-state"))
        XCTAssertEqual(SettingsChannelStore.channels(for: .telegram), ["ccm:telegram-state"])
        XCTAssertEqual(SettingsChannelStore.channels(for: .devices), ["ccm:dev-snapshot"])
        XCTAssertEqual(SettingsChannelStore.channels(for: .notify), ["ccm:phone-state"])
        XCTAssertEqual(SettingsChannelStore.channels(for: .about), ["ccm:capture-get", "ccm:agentdata-state", "ccm:full-access"])
    }
}
