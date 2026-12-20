import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureWorkspace

@MainActor
final class RightSideTests: XCTestCase {
    private func defaults() -> UserDefaults {
        UserDefaults(suiteName: "ws.side.\(UUID().uuidString)")!
    }

    func testClosedByDefaultWithChangesTabAndOrcaWidth() {
        let m = RightSideModel(defaults: defaults())
        XCTAssertFalse(m.open)
        XCTAssertEqual(m.tab, .changes)
        XCTAssertEqual(m.width, Dim.SideRight.width)
        XCTAssertNil(m.shownWidth)
    }

    func testToggleTabAndWidthArePersistedUnderNewKeys() {
        let d = defaults()
        let m = RightSideModel(defaults: d)
        m.toggle()
        m.select(.log)
        m.setWidth(420)
        XCTAssertEqual(d.string(forKey: "ccm.workspace.rightSide.open"), "1")
        XCTAssertEqual(d.string(forKey: "ccm.workspace.rightSide.tab"), "log")
        XCTAssertEqual(d.double(forKey: "ccm.workspace.rightSide.width"), 420)
        let again = RightSideModel(defaults: d)
        XCTAssertTrue(again.open)
        XCTAssertEqual(again.tab, .log)
        XCTAssertEqual(again.width, 420)
        again.toggle()
        XCTAssertEqual(d.string(forKey: RightSideModel.openKey), "0")
        XCTAssertFalse(RightSideModel(defaults: d).open)
    }

    func testBadPrefsFallBack() {
        let d = defaults()
        d.set("nope", forKey: RightSideModel.tabKey)
        d.set(5.0, forKey: RightSideModel.widthKey)
        d.set("yes", forKey: RightSideModel.openKey)
        let m = RightSideModel(defaults: d)
        XCTAssertEqual(m.tab, .changes)
        XCTAssertEqual(m.width, Dim.SideRight.min)
        XCTAssertFalse(m.open)
    }

    func testSelectOpensAndKeepsTab() {
        let m = RightSideModel(defaults: defaults())
        m.select(.files)
        XCTAssertTrue(m.open)
        XCTAssertEqual(m.tab, .files)
    }

    func testDragClampsBetweenMinAndRoom() {
        let m = RightSideModel(defaults: defaults())
        m.room = 1000
        m.resize(by: -500)
        XCTAssertEqual(m.width, Dim.SideRight.min)
        m.resize(by: 2000)
        XCTAssertEqual(m.width, 1000 - Dim.SideRight.mainMin)
        m.room = nil
        m.setWidth(5000)
        XCTAssertEqual(m.width, Dim.SideRight.max)
        m.resetWidth()
        XCTAssertEqual(m.width, Dim.SideRight.width)
    }

    func testFitHidesWhenWorkspaceTooNarrowButStaysOpen() {
        XCTAssertNil(RightSideFit.shown(open: false, width: 350, room: 1200))
        XCTAssertEqual(RightSideFit.shown(open: true, width: 350, room: 1200), 350)
        XCTAssertEqual(RightSideFit.shown(open: true, width: 350, room: 600), 280)
        XCTAssertEqual(RightSideFit.shown(open: true, width: 350, room: 540), 220)
        XCTAssertNil(RightSideFit.shown(open: true, width: 350, room: 500))
        let m = RightSideModel(defaults: defaults())
        m.setOpen(true)
        m.room = 500
        XCTAssertNil(m.shownWidth)
        XCTAssertTrue(m.open)
    }

    func testTabsMapToToolSourcesWithIconsAndLabels() {
        XCTAssertEqual(RightSideTab.allCases.map(\.source), [.changes, .files, .log])
        XCTAssertEqual(Set(RightSideTab.allCases.map(\.icon)).count, 3)
        for lang in [AppLanguage.en, .vi] {
            L.language = lang
            for t in RightSideTab.allCases { XCTAssertNotEqual(L.s(t.titleKey), t.titleKey) }
            for k in ["side.title", "side.hide", "side.empty.title", "side.empty.message", "cmd.sideRight"] { XCTAssertNotEqual(L.s(k), k) }
        }
        L.language = .en
        XCTAssertTrue(RightSideFit.labels(Dim.SideRight.width))
        XCTAssertFalse(RightSideFit.labels(Dim.SideRight.min))
    }

    func testWorkspaceModelOwnsSideWithSameDefaults() {
        let d = defaults()
        d.set("1", forKey: RightSideModel.openKey)
        XCTAssertTrue(WorkspaceModel(defaults: d).rightSide.open)
    }
}
