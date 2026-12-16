import XCTest
import OrreryUI
@preconcurrency import OrreryFFI
@testable import AppShell

@MainActor
final class StatusItemTests: XCTestCase {
    override func tearDown() {
        HostL10n.setLanguage(.en)
    }

    private func waiting(_ total: Int, running: Int = 0, errors: Int = 0, agent: String = "") -> String {
        let rows = (0..<min(total, 8)).map { ["id": "t\($0)", "agent": agent, "project": "p", "question": "ok?"] }
        let object: [String: Any] = ["total": total, "running": running, "errors": errors, "rows": rows]
        return String(data: try! JSONSerialization.data(withJSONObject: object, options: [.sortedKeys]), encoding: .utf8)!
    }

    private func model(_ w: String) -> TrayModel {
        HostL10n.setLanguage(.en)
        var m = TrayModel()
        m.waitingJson = w
        return m
    }

    func testIconFourStatesErrorOverNeedsOverRunning() {
        XCTAssertEqual(model(waiting(0)).view().icon, .idle)
        XCTAssertEqual(model(waiting(0, running: 2)).view().icon, .running)
        XCTAssertEqual(model(waiting(1, running: 2)).view().icon, .needs)
        XCTAssertEqual(model(waiting(1, running: 2, errors: 1)).view().icon, .error)
        XCTAssertEqual(Set(TrayIconState.allCases.map(\.symbol)).count, 4)
        XCTAssertTrue(TrayIconState.idle.isTemplate && TrayIconState.running.isTemplate)
        XCTAssertFalse(TrayIconState.needs.isTemplate || TrayIconState.error.isTemplate)
    }

    func testMenuGrowsWithWaitingCount() {
        let base = model(waiting(0)).view().items.count
        XCTAssertEqual(model(waiting(3)).view().items.count, base + 1 + 3 + 1)
        XCTAssertEqual(model(waiting(12)).view().items.count, base + 1 + 8 + 1)
        XCTAssertEqual(model(waiting(0)).view().items.count, base)
    }

    func testTitleAndTooltip() {
        XCTAssertEqual(model(waiting(0)).view().title, "")
        XCTAssertEqual(model(waiting(0)).view().tooltip, "Orrery")
        let v = model(waiting(2, running: 1)).view()
        XCTAssertEqual(v.title, "2")
        XCTAssertEqual(v.tooltip, "Orrery - 2 waiting for you, 1 running")
        XCTAssertEqual(model(waiting(1, errors: 4)).view().tooltip, "Orrery - 4 error, 1 waiting for you")
    }

    func testRowLabelAndClipComeFromCore() {
        func labels(_ m: TrayModel) -> [String] {
            m.view().items.compactMap { if case .waiting(_, let l) = $0 { l } else { nil } }
        }
        XCTAssertEqual(labels(model(waiting(1, agent: "claude"))), ["claude - p: ok?"])
        XCTAssertEqual(labels(model(waiting(1))), ["p: ok?"])
        let long = ["total": 1, "rows": [["id": "a", "agent": "", "project": "p", "question": String(repeating: "a", count: 90)]]] as [String: Any]
        let json = String(data: try! JSONSerialization.data(withJSONObject: long), encoding: .utf8)!
        XCTAssertEqual(labels(model(json)).first?.count, "p: ".count + 60)
    }

    func testViewCallsSummarizeWithLocaleAndJson() {
        var seen: [(String, String)] = []
        var m = model(waiting(0))
        m.summarize = { locale, json in
            seen.append((locale, json))
            return trayState(locale: locale, waitingJson: json)
        }
        _ = m.view()
        XCTAssertEqual(seen.count, 1)
        XCTAssertEqual(seen[0].0, "en")
        XCTAssertEqual(seen[0].1, waiting(0))
    }

    func testLoginCheckFollowsState() {
        var m = model(waiting(0))
        func check() -> TrayItem? { m.view().items.first { if case .check = $0 { true } else { false } } }
        XCTAssertEqual(check(), .check(.login, label: "Open at login", enabled: false, checked: false))
        m.login = true
        XCTAssertEqual(check(), .check(.login, label: "Open at login", enabled: true, checked: true))
    }

    func testLabelsFromCatalogEnAndVi() {
        func labels(_ m: TrayModel) -> [String] {
            m.view().items.compactMap { if case .action(_, let l, _) = $0 { l } else { nil } }
        }
        XCTAssertEqual(labels(model(waiting(0))), ["Open dashboard", "Compact window", "Open log folder", "Quit"])
        HostL10n.setLanguage(.vi)
        var vi = TrayModel()
        vi.waitingJson = waiting(2)
        XCTAssertTrue(labels(vi).contains("Thoát"))
        XCTAssertTrue(vi.view().items.contains(.header("Chờ chủ nhân (2)")))
    }

    func testGateOneSecondWithFakeClock() {
        var gate = TrayGate()
        let t0 = Date(timeIntervalSince1970: 1000)
        let a = model(waiting(0)).view()
        let b = model(waiting(1)).view()
        XCTAssertEqual(gate.poll(a, now: t0), .apply(a))
        XCTAssertEqual(gate.poll(a, now: t0.addingTimeInterval(0.1)), .skip)
        guard case .wait(let d) = gate.poll(b, now: t0.addingTimeInterval(0.25)) else { return XCTFail() }
        XCTAssertEqual(d, 0.75, accuracy: 0.001)
        XCTAssertEqual(gate.poll(b, now: t0.addingTimeInterval(0.5)), .skip)
        gate.release()
        XCTAssertEqual(gate.poll(b, now: t0.addingTimeInterval(1.0)), .apply(b))
    }

    func testDockLabel() {
        XCTAssertNil(DockModel.label(0))
        XCTAssertEqual(DockModel.label(3), "3")
        XCTAssertEqual(DockModel.label(9), "9")
        XCTAssertEqual(DockModel.label(10), "9+")
    }

    func testDockBadgeAndBounceOnlyInBackground() {
        var labels: [String?] = []
        var bounces = 0
        var active = false
        let dock = DockController(setLabel: { labels.append($0) }, isActive: { active }, attract: { bounces += 1 })
        dock.update(waiting: 1)
        XCTAssertEqual(labels.last ?? nil, "1")
        XCTAssertEqual(bounces, 1)
        dock.update(waiting: 1)
        XCTAssertEqual(bounces, 1)
        active = true
        dock.update(waiting: 2)
        XCTAssertEqual(bounces, 1)
        active = false
        dock.update(waiting: 12)
        XCTAssertEqual(labels.last ?? nil, "9+")
        XCTAssertEqual(bounces, 2)
        dock.update(waiting: 0)
        XCTAssertNil(labels.last ?? "x")
        dock.setBadge(count: 4)
        XCTAssertEqual(labels.last ?? nil, "4")
    }

    func testLinkHandlerPolicy() {
        let me = URL(fileURLWithPath: "/Applications/Orrery.app")
        let other = URL(fileURLWithPath: "/Applications/Orrery Preview.app")
        XCTAssertTrue(LinkHandlerPolicy.shouldRegister(channel: "stable", isDev: false, current: other, own: me))
        XCTAssertTrue(LinkHandlerPolicy.shouldRegister(channel: "stable", isDev: false, current: nil, own: me))
        XCTAssertFalse(LinkHandlerPolicy.shouldRegister(channel: "preview", isDev: false, current: other, own: me))
        XCTAssertTrue(LinkHandlerPolicy.shouldRegister(channel: "preview", isDev: false, current: nil, own: me))
        XCTAssertFalse(LinkHandlerPolicy.shouldRegister(channel: "stable", isDev: true, current: other, own: me))
        XCTAssertFalse(LinkHandlerPolicy.shouldRegister(channel: "preview", isDev: true, current: nil, own: me))
        XCTAssertFalse(LinkHandlerPolicy.shouldRegister(channel: "stable", isDev: false, current: me, own: me))
        XCTAssertTrue(LinkHandlerPolicy.isDev(bundleId: "dev.ccm.orrery.shell", bundleURL: me))
        XCTAssertTrue(LinkHandlerPolicy.isDev(bundleId: "x", bundleURL: URL(fileURLWithPath: "/tmp/.build/debug/orrery")))
        XCTAssertFalse(LinkHandlerPolicy.isDev(bundleId: "dev.ccm.monitor", bundleURL: me))
    }
}
