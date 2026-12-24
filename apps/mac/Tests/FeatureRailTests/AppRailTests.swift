import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureRail

@MainActor
final class AppRailTests: XCTestCase {
    func testOrcaMetrics() {
        XCTAssertEqual(Dim.AppRail.width, 40)
        XCTAssertEqual(Dim.AppRail.button, 28)
    }

    func testEveryStopIsUniqueAndLabelled() {
        let all = AppRailStops.all
        XCTAssertEqual(AppRailStops.pages.first, AppRailStops.workspace)
        XCTAssertEqual(AppRailStops.footer.map(\.id), ["settings", "help"])
        XCTAssertEqual(Set(all.map(\.id)).count, all.count)
        XCTAssertEqual(Set(all.map(\.icon)).count, all.count)
        XCTAssertEqual(Set(all.map(\.titleKey)).count, all.count)
        XCTAssertEqual(Set(all.map(\.testId)).count, all.count)
        for lang in [AppLanguage.en, .vi] {
            L.language = lang
            for s in all { XCTAssertNotEqual(s.title, s.titleKey, s.id) }
            XCTAssertNotEqual(L.s("appRail.label"), "appRail.label")
        }
        L.language = .en
    }

    func testPagesCoverEveryTopLevelPage() {
        XCTAssertEqual(AppRailStops.pages.map(\.id), ["workspace", "inbox", "orbit", "usage", "run", "devices", "disk", "history"])
        XCTAssertEqual(AppRailStops.stop("disk"), AppRailStops.disk)
        XCTAssertNil(AppRailStops.stop("nope"))
    }

    func testOrbitStopHidesUnlessEnabled() {
        XCTAssertTrue(AppRailStops.visiblePages(orbit: true).contains(AppRailStops.orbit))
        XCTAssertFalse(AppRailStops.visiblePages(orbit: false).contains(AppRailStops.orbit))
        XCTAssertEqual(AppRailStops.visiblePages(orbit: false).count, AppRailStops.pages.count - 1)
        XCTAssertFalse(CommandId.orbitEnabled)
    }

    func testInboxLabelCarriesWaitingCount() {
        L.language = .en
        XCTAssertEqual(AppRailStops.label(AppRailStops.inbox, count: 0), "Needs you")
        XCTAssertEqual(AppRailStops.label(AppRailStops.inbox, count: 3), "Needs you, 3 waiting")
        XCTAssertEqual(AppRailStops.label(AppRailStops.orbit, count: 3), "Orbit")
    }
}
