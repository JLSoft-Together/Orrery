import XCTest
import OrreryUI
@testable import AppShell

@MainActor
final class StatusItemTests: XCTestCase {
    override func tearDown() {
        HostL10n.setLanguage(.en)
    }

    private func waiting(_ total: Int, running: Int = 0, errors: Int = 0) -> TrayWaiting {
        let rows = (0..<min(total, 8)).map { TrayRow(id: "t\($0)", agent: "", project: "p", question: "ok?") }
        return TrayWaiting(total: total, running: running, errors: errors, rows: rows)
    }

    private func model(_ w: TrayWaiting) -> TrayModel {
        HostL10n.setLanguage(.en)
        var m = TrayModel()
        m.waiting = w
        return m
    }

    func testIconFourStatesErrorOverNeedsOverRunning() {
        XCTAssertEqual(TrayIconState.resolve(waiting: 0, running: 0, errors: 0), .idle)
        XCTAssertEqual(TrayIconState.resolve(waiting: 0, running: 2, errors: 0), .running)
        XCTAssertEqual(TrayIconState.resolve(waiting: 1, running: 2, errors: 0), .needs)
        XCTAssertEqual(TrayIconState.resolve(waiting: 1, running: 2, errors: 1), .error)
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

    func testRowLabelAndClip() {
        XCTAssertEqual(TrayText.rowLabel(TrayRow(id: "a", agent: "claude", project: "p", question: "ok?")), "claude - p: ok?")
        XCTAssertEqual(TrayText.rowLabel(TrayRow(id: "a", agent: "", project: "p", question: "ok?")), "p: ok?")
        XCTAssertEqual(TrayText.clip(String(repeating: "a", count: 90), max: 60).count, 60)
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
        vi.waiting = waiting(2)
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
