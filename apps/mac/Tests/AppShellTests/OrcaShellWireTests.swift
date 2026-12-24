import AppKit
import XCTest
import FeatureWorkspace
import FeatureRail
import OrreryBridge
import OrreryFFI
import OrreryUI
@testable import Router
@testable import AppShell

@MainActor
final class OrcaShellWireTests: XCTestCase {
    func makeApp(_ suite: String) -> (AppModel, UserDefaults) {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        return (AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d), d)
    }

    func testCmdLIsUniqueAndRoutesEvenFromTerminal() {
        let chord = Shortcut("l", .command)
        XCTAssertEqual(CommandId.sideRight.shortcut, chord)
        XCTAssertEqual(CommandId.allCases.filter { $0.shortcut == chord }, [.sideRight])
        XCTAssertEqual(KeyRouter.decide(chord, keyCode: 37, ctx: KeyContext(), menuChords: []), .command(.sideRight))
        XCTAssertEqual(KeyRouter.decide(chord, keyCode: 37, ctx: KeyContext(terminalFocused: true), menuChords: []), .command(.sideRight))
    }

    func testViewMenuCarriesCmdL() {
        let router = CommandRouter(perform: { _ in })
        let target = MenuTarget(router: router, state: { _ in MenuItemState(enabled: true, check: nil) })
        let menu = MenuController(target: target, specJson: { menuSpecJson(overridesJson: nil) }).makeMenu()
        let view = menu.items.first { $0.submenu?.items.contains { ($0.representedObject as? String) == CommandId.sideRight.rawValue } == true }
        let item = view?.submenu?.items.first { ($0.representedObject as? String) == CommandId.sideRight.rawValue }
        XCTAssertEqual(item?.keyEquivalent, "l")
        XCTAssertEqual(item?.keyEquivalentModifierMask.intersection([.command, .control, .option, .shift]), .command)
    }

    func testCmdLTogglesAndRemembers() {
        let (app, d) = makeApp("orca.side.toggle")
        XCTAssertFalse(app.rightSide.open)
        XCTAssertTrue(app.sideRightAllowed)
        app.perform(.sideRight)
        XCTAssertTrue(app.rightSide.open)
        XCTAssertEqual(d.string(forKey: RightSideModel.openKey), "1")
        XCTAssertEqual(app.sideRightWidth, Dim.SideRight.width)
        app.perform(.sideRight)
        XCTAssertFalse(app.rightSide.open)
        XCTAssertNil(app.sideRightWidth)
        app.rightSide.select(.files)
        let (again, _) = makeAppKeeping("orca.side.toggle")
        XCTAssertTrue(again.rightSide.open)
        XCTAssertEqual(again.rightSide.tab, .files)
    }

    func makeAppKeeping(_ suite: String) -> (AppModel, UserDefaults) {
        let d = UserDefaults(suiteName: suite)!
        return (AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d), d)
    }

    func testCmdLFromAnotherPageGoesToWorkspaceAndOpens() {
        let (app, _) = makeApp("orca.side.page")
        app.page = .orbit
        XCTAssertNil(app.sideRightWidth)
        app.perform(.sideRight)
        XCTAssertEqual(app.page, .workspace)
        XCTAssertTrue(app.rightSide.open)
        app.page = .inbox
        XCTAssertNil(app.sideRightWidth)
        app.showSideRight(.log)
        XCTAssertEqual(app.page, .workspace)
        XCTAssertEqual(app.rightSide.tab, .log)
    }

    func testSideEmbedsToolViewsForTheFocusedProjectAndToolTabsStillOpen() {
        let (app, _) = makeApp("orca.side.embed")
        XCTAssertNil(app.sideRoot)
        app.workspace.layout.openShell(title: "sh", cwd: "/work/proj")
        XCTAssertEqual(app.sideRoot, "/work/proj")
        let tab = app.sideTab(.changes, root: "/work/proj")
        XCTAssertEqual(tab.source, .changes)
        XCTAssertEqual(tab.cwd, "/work/proj")
        XCTAssertTrue(app.changesModel(for: tab) === app.changesModel(for: app.sideTab(.changes, root: "/work/proj")))
        XCTAssertTrue(app.workspace.layout.allTabs.allSatisfy { $0.source != .changes })
        app.perform(.changes)
        XCTAssertEqual(app.workspace.layout.allTabs.filter { $0.source == .changes }.count, 1)
    }

    func testSideModelCacheKeepsSixProjects() {
        let (app, _) = makeApp("orca.side.lru")
        let first = app.sideTab(.log, root: "/p0")
        _ = app.logModel(for: first)
        app.toolModels.keepSide(first.id)
        for i in 1...ToolModelCache.sideKeep { app.toolModels.keepSide(app.sideTab(.log, root: "/p\(i)").id) }
        XCTAssertNil(app.logModel(tabId: first.id))
    }

    func testAppRailSelectsPagesAndReflectsCurrentPage() {
        let (app, _) = makeApp("orca.rail.pages")
        XCTAssertEqual(app.appRailSelected, AppRailStops.workspace.id)
        for stop in AppRailStops.visiblePages(orbit: app.orbitEnabled) {
            app.selectAppRail(stop)
            XCTAssertEqual(app.page, AppRailRoute.page(for: stop.id), stop.id)
            XCTAssertEqual(app.appRailSelected, stop.id)
        }
        app.selectAppRail(AppRailStops.history)
        XCTAssertEqual(app.page, .history)
        app.selectAppRail(AppRailStops.settings)
        XCTAssertEqual(app.page, .settings)
        XCTAssertEqual(app.appRailSelected, AppRailStops.settings.id)
        app.selectAppRail(AppRailStops.workspace)
        app.selectAppRail(AppRailStops.orbit)
        XCTAssertEqual(app.page, .workspace)
        app.orbitEnabled = true
        app.selectAppRail(AppRailStops.orbit)
        XCTAssertEqual(app.page, .orbit)
    }

    func testRouteRoundTripsEveryPage() {
        for page in [AppPage.workspace, .inbox, .orbit, .usage, .run, .devices, .disk, .history, .settings] {
            XCTAssertEqual(AppRailRoute.page(for: AppRailRoute.stop(for: page)), page)
        }
        XCTAssertNil(AppRailRoute.page(for: AppRailStops.help.id))
    }
}
