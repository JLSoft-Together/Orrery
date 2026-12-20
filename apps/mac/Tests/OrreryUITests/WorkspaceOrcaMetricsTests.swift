import XCTest
import OrreryBridge
@testable import OrreryUI

final class WorkspaceOrcaMetricsTests: XCTestCase {
    func testTabMetrics() {
        XCTAssertEqual(Dim.Tabs.height, 26)
        XCTAssertEqual(Dim.Tabs.radius, 8)
        XCTAssertEqual(Dim.Tabs.min, 88)
        XCTAssertEqual(Dim.Tabs.max, 220)
        XCTAssertEqual(Dim.Tabs.stripHeight, 36)
    }

    func testDividersSitOnlyBetweenTwoUnselectedTabs() {
        let got = (0..<5).map { TabDivider.between(active: 2, count: 5, index: $0) }
        XCTAssertEqual(got, [true, false, false, true, false])
        XCTAssertFalse(TabDivider.between(active: 0, count: 1, index: 0))
        XCTAssertEqual((0..<3).map { TabDivider.between(active: 0, count: 3, index: $0) }, [false, true, false])
        XCTAssertEqual((0..<3).map { TabDivider.between(active: -1, count: 3, index: $0) }, [true, true, false])
    }

    func testStatusMarkShapes() {
        XCTAssertEqual(StatusMarkPlan.shape(.working), .spinner)
        XCTAssertEqual(StatusMarkPlan.shape(.waiting), .glyph(.questionBubble))
        XCTAssertEqual(StatusMarkPlan.shape(.done), .glyph(.check))
        for s in SessionStatus.allCases where s != .working { XCTAssertNotEqual(StatusMarkPlan.shape(s), .spinner) }
        let shapes = SessionStatus.allCases.filter { $0 != .stale }.map { StatusMarkPlan.shape($0) }
        XCTAssertEqual(Set(shapes.map { "\($0)" }).count, shapes.count)
    }

    func testSpinnerTurnsInTwelveSteps() {
        let t0 = Date(timeIntervalSinceReferenceDate: 1000)
        var seen = Set<Int>()
        for i in 0..<24 {
            let turn = StatusMarkPlan.turn(at: t0.addingTimeInterval(Double(i) * Double(Dim.StatusMark.stepMs) / 1000))
            XCTAssertTrue((0..<Dim.AgentMark.steps).contains(turn))
            seen.insert(turn)
        }
        XCTAssertEqual(seen.count, Dim.AgentMark.steps)
        XCTAssertEqual(StatusMarkPlan.stroke(side: Dim.AgentMark.box), Dim.AgentMark.stroke)
        XCTAssertEqual(StatusMarkPlan.stroke(side: Dim.AgentMark.boxLarge), Dim.AgentMark.strokeLarge)
        XCTAssertEqual(StatusMarkPlan.arcStartDegrees(turn: 0), -90 - Dim.StatusMark.arc / 2 * 360, accuracy: 1e-9)
        XCTAssertEqual(StatusMarkPlan.arcStartDegrees(turn: 3) - StatusMarkPlan.arcStartDegrees(turn: 0), 90, accuracy: 1e-9)
    }

    func testDividerLook() {
        XCTAssertEqual(DividerLook.line, 1)
        XCTAssertEqual(DividerLook.mark, 2)
        XCTAssertEqual(DividerLook.hoverWidth, 10)
        XCTAssertEqual(DividerLook.fill(dragging: false), 0.06)
        XCTAssertGreaterThan(DividerLook.fill(dragging: true), DividerLook.fill(dragging: false))
        XCTAssertEqual(DividerLook.delayMs, 200)
        XCTAssertFalse(DividerLook.shows(hoverElapsedMs: 199))
        XCTAssertTrue(DividerLook.shows(hoverElapsedMs: 200))
    }

    func testRailRowStyles() {
        XCTAssertEqual(ListRowStyle.railHost.height, 32)
        XCTAssertEqual(ListRowStyle.railProject.height, 28)
        XCTAssertEqual(ListRowStyle.railAgent.height, 24)
        XCTAssertEqual(ListRowStyle.railWorktree.radius, 10)
        XCTAssertGreaterThan(ListRowStyle.railWorktree.height, ListRowStyle.railProject.height)
        for style in [ListRowStyle.railHost, .railProject, .railWorktree, .railAgent] { XCTAssertEqual(style.tint, .rail) }
        XCTAssertEqual(ListRowStyle.standard.tint, .standard)
    }

    func testRailTintsAreThePerThemeRatios() {
        XCTAssertEqual(Dim.Tint.selected(dark: false), 0.075)
        XCTAssertEqual(Dim.Tint.selected(dark: true), 0.09)
        XCTAssertEqual(Dim.Tint.hover(dark: false), 0.045)
        XCTAssertEqual(Dim.Tint.hover(dark: true), 0.055)
    }

    func testTerminalFontDefaultAppliesOnlyWhenUnset() {
        XCTAssertEqual(CGFloat(Prefs.terminalFontSizeDefault), Dim.Terminal.fontSize)
        let suite = "orca-term-\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suite)!
        defer { defaults.removePersistentDomain(forName: suite) }
        _ = Prefs.registered(defaults)
        XCTAssertEqual(defaults.integer(forKey: Prefs.terminalFontSize), 14)
        XCTAssertNil(defaults.persistentDomain(forName: suite)?[Prefs.terminalFontSize])
        defaults.set(16, forKey: Prefs.terminalFontSize)
        _ = Prefs.registered(defaults)
        XCTAssertEqual(defaults.integer(forKey: Prefs.terminalFontSize), 16)
        defaults.set(13, forKey: Prefs.terminalFontSize)
        _ = Prefs.registered(defaults)
        XCTAssertEqual(defaults.integer(forKey: Prefs.terminalFontSize), 13)
    }

    func testTerminalPalettesKeepContrast() {
        for id in [ThemeId.orreryDark, .orreryLight] {
            let t = id.palette.terminal
            XCTAssertGreaterThanOrEqual(RGBA.contrast(t.foreground, t.background), Dim.TermFit.minContrast, id.rawValue)
        }
    }

    func testComposerChipsDoNotRepeatTheirSymbol() {
        XCTAssertFalse(L.s("chat.composer.file").contains("@"))
        XCTAssertFalse(L.s("chat.composer.command").contains("/"))
        XCTAssertNotEqual(L.s("chat.composer.send"), "chat.composer.send")
        XCTAssertEqual(Dim.Composer.radius, 14)
        XCTAssertEqual(Dim.Composer.text, 14)
        XCTAssertEqual(Dim.Composer.pad, 6)
    }
}
