import XCTest
import OrreryUI
@testable import FeatureWorkspace

final class ChatOrcaTests: XCTestCase {
    func testColumnIsCappedAt736() {
        XCTAssertEqual(ChatMetrics.column(width: 2000), 736)
        XCTAssertEqual(ChatMetrics.column(width: 800), 736)
        XCTAssertEqual(ChatMetrics.column(width: 700), 700 - 32)
        XCTAssertEqual(ChatMetrics.column(width: 500), 500 - 24)
        XCTAssertEqual(ChatMetrics.column(width: 10), 0)
    }

    func testMarginsGrowOnWidePanes() {
        XCTAssertEqual(ChatMetrics.margin(width: 639), Dim.Chat.margin)
        XCTAssertEqual(ChatMetrics.margin(width: 640), Dim.Chat.marginWide)
    }

    func testUserBubbleIsEightyPercentOfTheColumn() {
        XCTAssertEqual(ChatMetrics.userMax(column: 736), 736 * 0.8, accuracy: 1e-9)
        XCTAssertEqual(Dim.Chat.userRadius, 14)
        XCTAssertEqual(Dim.Chat.text, 14)
        XCTAssertEqual(Dim.Chat.line, 1.625)
    }

    func testLineSpacingReachesTheLineRatio() {
        let natural = Dim.Chat.text * ChatMetrics.naturalLine
        XCTAssertEqual(natural + ChatMetrics.lineSpacing, Dim.Chat.text * Dim.Chat.line, accuracy: 1e-9)
        XCTAssertGreaterThan(ChatMetrics.lineSpacing, 0)
    }

    func testOnlyTerminalsOfUnfocusedGroupsDim() {
        let shell = PaneTab(id: "a", source: .shell, title: "a", cwd: nil)
        let chat = PaneTab(id: "b", source: .shell, title: "b", cwd: nil, mode: .chat)
        let changes = PaneTab(id: "c", source: .changes, title: "c", cwd: nil)
        XCTAssertEqual(PaneFocusDim.opacity(tab: shell, focused: false, groups: 2), 0.9)
        XCTAssertEqual(PaneFocusDim.opacity(tab: shell, focused: true, groups: 2), 1)
        XCTAssertEqual(PaneFocusDim.opacity(tab: shell, focused: false, groups: 1), 1)
        XCTAssertEqual(PaneFocusDim.opacity(tab: chat, focused: false, groups: 3), 1)
        XCTAssertEqual(PaneFocusDim.opacity(tab: changes, focused: false, groups: 3), 1)
    }
}

final class PaneFocusVeilTests: XCTestCase {
    func testVeilOnlyForUnfocusedTerminalWithFocusedGroupAndNoZoom() {
        let shell = PaneTab(id: "a", source: .shell, title: "a", cwd: nil)
        XCTAssertTrue(PaneFocusDim.dimmed(tab: shell, focused: false, shownGroups: 2, zoomed: false, hasFocusedGroup: true))
        XCTAssertFalse(PaneFocusDim.dimmed(tab: shell, focused: false, shownGroups: 2, zoomed: true, hasFocusedGroup: true))
        XCTAssertFalse(PaneFocusDim.dimmed(tab: shell, focused: false, shownGroups: 2, zoomed: false, hasFocusedGroup: false))
        XCTAssertFalse(PaneFocusDim.dimmed(tab: shell, focused: false, shownGroups: 1, zoomed: false, hasFocusedGroup: true))
        XCTAssertFalse(PaneFocusDim.dimmed(tab: shell, focused: true, shownGroups: 2, zoomed: false, hasFocusedGroup: true))
        XCTAssertEqual(PaneFocusDim.veilAlpha(), 1 - Dim.Panes.unfocused, accuracy: 1e-9)
    }
}
