import XCTest
import FeatureWorkspace
@testable import OrreryBridge
import OrreryUI
@testable import Router

@MainActor
final class GitLogWiringTests: XCTestCase {
    func makeApp(_ suite: String) -> AppModel {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        return AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
    }

    func testGitLogCommandOpensLogPaneForTheFocusedProject() throws {
        let app = makeApp("gitlog.wire.open")
        app.workspace.layout.openShell(title: "sh", cwd: "/work/proj")
        app.perform(.gitLog)
        let tab = try XCTUnwrap(app.workspace.layout.allTabs.first { $0.source == .log })
        XCTAssertEqual(tab.cwd, "/work/proj")
        XCTAssertEqual(app.workspace.focusedTab?.id, tab.id)
        XCTAssertEqual(app.page, .workspace)
        app.perform(.gitLog)
        XCTAssertEqual(app.workspace.layout.allTabs.filter { $0.source == .log }.count, 1)
    }

    func testGitLogCommandNeedsAProject() {
        let app = makeApp("gitlog.wire.none")
        app.perform(.gitLog)
        XCTAssertTrue(app.workspace.layout.allTabs.allSatisfy { $0.source != .log })
    }

    func testLogModelIsCachedPerTabAndDroppedOnClose() throws {
        let app = makeApp("gitlog.wire.cache")
        app.workspace.layout.openShell(title: "sh", cwd: "/work/proj")
        app.perform(.gitLog)
        let tab = try XCTUnwrap(app.workspace.layout.allTabs.first { $0.source == .log })
        let before = app.channels.listenerCount
        let a = app.logModel(for: tab)
        XCTAssertTrue(a === app.logModel(for: tab))
        XCTAssertEqual(app.channels.listenerCount, before + 1)
        XCTAssertEqual(a.repo, "/work/proj")
        XCTAssertNotNil(app.logModel(tabId: tab.id))
        app.closeTab(tab.id)
        XCTAssertNil(app.logModel(tabId: tab.id))
        XCTAssertEqual(app.channels.listenerCount, before)
    }

    func testChangesModelReportsLoadsToTheLogWiring() throws {
        let app = makeApp("gitlog.wire.changes")
        app.workspace.layout.openTool(.changes, title: "Ch", cwd: "/work/proj")
        let tab = try XCTUnwrap(app.workspace.layout.allTabs.first)
        XCTAssertNotNil(app.changesModel(for: tab).onLoaded)
    }

    func testGitLogCommandHasChordAndTitle() {
        XCTAssertEqual(CommandId.gitLog.shortcut, Shortcut("l", [.command, .shift]))
        XCTAssertEqual(CommandId.allCases.filter { $0.shortcut == CommandId.gitLog.shortcut }, [.gitLog])
        for lang in [AppLanguage.en, .vi] {
            L.language = lang
            XCTAssertNotEqual(L.s(CommandId.gitLog.titleKey), CommandId.gitLog.titleKey)
            XCTAssertNotEqual(L.s("log.tab"), "log.tab")
            XCTAssertNotEqual(L.s("changes.openLog"), "changes.openLog")
        }
        L.language = .en
    }
}
