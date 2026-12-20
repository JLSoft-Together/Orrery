import XCTest
import SwiftUI
@testable import OrreryUI

final class DimTokenTests: XCTestCase {
    func testFrameAndChrome() {
        XCTAssertEqual(Dim.Frame.titleBar, 36)
        XCTAssertEqual(Size.titleBar, Dim.Frame.titleBar)
        XCTAssertEqual(Dim.Frame.pad, 6)
        XCTAssertEqual(Dim.Frame.cardRadius, 8)
        XCTAssertEqual(Dim.StatusBar.height, 24)
        XCTAssertEqual(Size.statusBar, 24)
        XCTAssertEqual(Dim.StatusBar.padX, 14)
        XCTAssertEqual(Dim.StatusBar.quotaText, 11)
        XCTAssertEqual(TypeStyle.caption.spec.size, Dim.StatusBar.quotaText)
        XCTAssertEqual(Dim.StatusBar.quotaMeterWidth, Size.meter)
    }

    func testButtonLadder() {
        XCTAssertEqual([Dim.Button.lg, Dim.Button.md, Dim.Button.sm, Dim.Button.xs], [36, 32, 28, 24])
        XCTAssertEqual([Dim.Button.lgPadX, Dim.Button.mdPadX, Dim.Button.smPadX, Dim.Button.xsPadX], [16, 12, 10, 8])
        XCTAssertEqual(Dim.Button.radius, 8)
    }

    func testOverlays() {
        XCTAssertEqual(Dim.Dialog.radius, 10)
        XCTAssertEqual([Dim.Dialog.sm, Dim.Dialog.md, Dim.Dialog.lg, Dim.Dialog.xl], [420, 480, 520, 680])
        XCTAssertEqual(Dim.Dialog.pad, 20)
        XCTAssertEqual(Dim.Menu.radius, 12)
        XCTAssertEqual(Dim.Menu.pad, 6)
        XCTAssertEqual(Dim.Menu.minWidth, 176)
        XCTAssertEqual(Dim.Menu.row, 26)
        XCTAssertEqual(Dim.Toast.width, 416)
        XCTAssertEqual(Dim.Toast.radius, 10)
        XCTAssertEqual(Dim.PaletteBox.width, 660)
        XCTAssertEqual(Dim.PaletteBox.radius, 14)
        XCTAssertEqual(Dim.PaletteBox.field, 48)
    }

    func testWorkspaceRegions() {
        XCTAssertEqual(Dim.Tabs.height, 26)
        XCTAssertEqual(Dim.Tabs.radius, 8)
        XCTAssertEqual(Dim.Tabs.min, 88)
        XCTAssertEqual(Dim.Tabs.max, 220)
        XCTAssertLessThan(Dim.Tabs.min, Dim.Tabs.max)
        XCTAssertEqual(Dim.PaneHead.height, 24)
        XCTAssertEqual(Dim.Rail.width, 280)
        XCTAssertTrue((Dim.Rail.min...Dim.Rail.max).contains(Dim.Rail.width))
        XCTAssertEqual(Dim.Rail.projectRow, 28)
        XCTAssertEqual(Dim.Rail.agentRow, 24)
        XCTAssertEqual(Dim.Rail.indent, Space.treeIndent)
        XCTAssertEqual(Dim.SideRight.width, 350)
        XCTAssertGreaterThanOrEqual(Dim.SideRight.width, Dim.SideRight.min)
        XCTAssertEqual(Dim.AppRail.width, 40)
        XCTAssertEqual(Dim.CodeView.row, 19)
        XCTAssertEqual(Dim.Files.row, 26)
        XCTAssertEqual(Dim.Files.rowIcon, 12)
        XCTAssertEqual(Dim.Changes.row, 24)
        XCTAssertEqual(Dim.GitLog.lane, 11)
        XCTAssertEqual(Dim.Chat.column, 736)
        XCTAssertEqual(Dim.Composer.radius, 14)
    }

    func testControls() {
        XCTAssertEqual(Dim.Toggle.width, 36)
        XCTAssertEqual(Dim.Toggle.height, 20)
        XCTAssertEqual(Dim.Toggle.widthSmall, 24)
        XCTAssertEqual(Dim.Toggle.heightSmall, 14)
        XCTAssertLessThan(Dim.Toggle.knob, Dim.Toggle.height)
        XCTAssertLessThan(Dim.Toggle.knobSmall, Dim.Toggle.heightSmall)
        XCTAssertEqual(Dim.Toggle.check, 16)
        XCTAssertEqual(Dim.Toggle.radio, 16)
        XCTAssertEqual(Dim.Field.height, 36)
        XCTAssertEqual(Dim.Field.heightSmall, 28)
        XCTAssertEqual(Dim.Field.radius, 8)
        XCTAssertEqual(Dim.Keycap.height, 20)
        XCTAssertEqual(Dim.Keycap.minWidth, 24)
        XCTAssertEqual(Dim.Empty.ring, 48)
        XCTAssertEqual(Dim.Empty.icon, 24)
    }

    func testTints() {
        XCTAssertEqual(Dim.Tint.selected(dark: false), 0.075)
        XCTAssertEqual(Dim.Tint.selected(dark: true), 0.09)
        XCTAssertEqual(Dim.Tint.hover(dark: false), 0.045)
        XCTAssertEqual(Dim.Tint.hover(dark: true), 0.055)
        for dark in [false, true] {
            XCTAssertLessThan(Dim.Tint.hover(dark: dark), Dim.Tint.selected(dark: dark))
        }
    }

    func testTimingLadder() {
        let ms = [Dim.Timing.windowButtonMs, Dim.Timing.splitMs, Dim.Timing.colorMs, Dim.Timing.unfoldMs, Dim.Timing.fadeMs, Dim.Timing.sheetEnterMs]
        XCTAssertEqual(ms, [100, 120, 150, 180, 200, 300])
        XCTAssertEqual(Dim.Timing.seconds(Dim.Timing.colorMs), 0.15, accuracy: 1e-9)
        XCTAssertEqual(Dim.Timing.tooltipDelayMs, 600)
    }

    func testTypeLadder() {
        XCTAssertEqual(TypeStyle.tiny.spec.size, 10)
        XCTAssertEqual(TypeStyle.bodyLarge.spec.size, Dim.Chat.text)
        XCTAssertEqual(TypeStyle.bodyLargeStrong.spec.weight, .medium)
        XCTAssertEqual(TypeStyle.heading.spec.size, 18)
        XCTAssertEqual(TypeStyle.pageTitle.spec.size, 24)
        XCTAssertEqual(Space.pad, 16)
        XCTAssertEqual(Space.padLg, Dim.Dialog.pad)
    }

    func testShellCardInsets() {
        let full = ShellCardInsets.make(railShown: true, statusShown: true)
        XCTAssertEqual(full, EdgeInsets(top: 0, leading: 0, bottom: 0, trailing: 6))
        let focus = ShellCardInsets.make(railShown: false, statusShown: false)
        XCTAssertEqual(focus, EdgeInsets(top: 0, leading: 6, bottom: 6, trailing: 6))
    }

    func testTitleDoubleClickFollowsSystemPreference() {
        XCTAssertEqual(TitleDoubleClick.action(nil), .zoom)
        XCTAssertEqual(TitleDoubleClick.action("Maximize"), .zoom)
        XCTAssertEqual(TitleDoubleClick.action("Fill"), .zoom)
        XCTAssertEqual(TitleDoubleClick.action("Minimize"), .minimize)
        XCTAssertEqual(TitleDoubleClick.action("None"), .none)
    }

    func testTitleDoubleClickFallsBackToLegacyMinimizeKey() {
        XCTAssertEqual(TitleDoubleClick.resolve(action: nil, legacyMinimize: true), .minimize)
        XCTAssertEqual(TitleDoubleClick.resolve(action: nil, legacyMinimize: false), .zoom)
        XCTAssertEqual(TitleDoubleClick.resolve(action: nil, legacyMinimize: nil), .zoom)
        XCTAssertEqual(TitleDoubleClick.resolve(action: "Maximize", legacyMinimize: true), .zoom)
    }

    @MainActor func testDragViewDoesNotLetAppKitMoveWindowTwice() {
        let v = WindowDragArea.DragView()
        XCTAssertFalse(v.mouseDownCanMoveWindow)
        XCTAssertTrue(v.acceptsFirstMouse(for: nil))
    }
}
