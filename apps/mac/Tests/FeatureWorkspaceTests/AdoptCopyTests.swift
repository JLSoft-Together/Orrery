import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureWorkspace

@MainActor
final class AdoptCopyTests: XCTestCase {
    private let codes = ["notFound", "inPane", "provider", "noCwd", "pid", "self", "unavailable", "newTurn", "session", "timeout", "stuck", "denied", "x"]

    func testEveryKeyResolvesInBothLanguagesWithoutDashOrMiddleDot() {
        let was = L.language
        defer { L.language = was }
        var keys = ["adopt.open", "adopt.tag", "adopt.tip", "adopt.fresh", "adopt.waitOpen", "adopt.cancel", "adopt.done", "adopt.canceled", "adopt.failed", "adopt.banner.waiting", "adopt.banner.asking", "adopt.banner.stopping"]
        keys += AdoptPlan.allCases.flatMap { [$0.titleKey, $0.bodyKey] }
        keys += codes.map(AdoptChannel.reasonKey)
        for language in [AppLanguage.vi, .en] {
            L.language = language
            for key in keys {
                let text = L.s(key)
                XCTAssertNotEqual(text, key)
                XCTAssertFalse(text.contains("\u{2014}") || text.contains("\u{00b7}"), key)
            }
        }
    }

    func testDialogTextFollowsPlanAndFresh() {
        let was = L.language
        defer { L.language = was }
        L.language = .en
        XCTAssertEqual(AdoptCopy.title(.idle, name: "Fix"), "Open \"Fix\" in Orrery?")
        XCTAssertEqual(AdoptCopy.title(.busy, name: "Fix"), "Session is running a turn")
        XCTAssertFalse(AdoptCopy.body(.idle, fresh: false).contains(L.s("adopt.fresh")))
        XCTAssertTrue(AdoptCopy.body(.idle, fresh: true).hasSuffix(L.s("adopt.fresh")))
        XCTAssertEqual(AdoptCopy.confirm(.asking), "Wait, then open")
        XCTAssertEqual(AdoptCopy.failed(name: "Fix", code: "stuck"), "Could not open \"Fix\" in Orrery: the agent did not exit within 10 seconds")
    }

    func testExternalSessionPinsTheOpenButtonInThePaneHead() {
        var layout = WorkspaceLayout()
        layout.openSession(SessionRef(id: "t1"), title: "s", cwd: "/w")
        let tab = layout.allTabs[0]
        var info = PaneHeaderInfo(machine: "m", project: "p", branch: nil, status: .idle)
        XCTAssertFalse(PaneHeadPlan.make(tab: tab, info: info, focusMode: false, zoomHidden: 0, queueCount: 0).pinned.contains(.adopt))
        info.external = true
        XCTAssertTrue(PaneHeadPlan.make(tab: tab, info: info, focusMode: false, zoomHidden: 0, queueCount: 0).pinned.contains(.adopt))
    }
}
