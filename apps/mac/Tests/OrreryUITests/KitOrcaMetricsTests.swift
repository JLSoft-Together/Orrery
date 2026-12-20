import XCTest
import SwiftUI
@testable import OrreryUI

@MainActor
final class KitOrcaMetricsTests: XCTestCase {
    func store() -> ThemeStore {
        ThemeStore(defaults: UserDefaults(suiteName: "orca-\(UUID().uuidString)")!, override: ThemeId.galaxy.rawValue)
    }

    func testButtonSizes() {
        XCTAssertEqual(KitButtonSize.allCases.map(\.height), [36, 32, 28, 24])
        XCTAssertEqual(KitButtonSize.allCases.map { $0.padX() }, [16, 12, 10, 8])
        XCTAssertEqual(KitButtonSize.allCases.map(\.text), [14, 14, 12, 12])
        XCTAssertEqual(KitButtonSize.allCases.map(\.style.spec.size), [14, 14, 12, 12])
        XCTAssertEqual(KitButtonSize.sm.height, Size.button)
        XCTAssertEqual(KitButtonSize.xs.icon, 12)
        XCTAssertEqual(KitButtonSize.lg.icon, 16)
    }

    func testButtonFaceHeightMatchesSize() {
        for size in KitButtonSize.allCases {
            let host = NSHostingView(rootView: ControlFace(variant: .secondary, size: size) { Text("x") }.environment(store()))
            XCTAssertEqual(host.fittingSize.height, size.height, accuracy: 0.5)
        }
    }

    func testSwitchMetrics() {
        let full = KitSwitchMetrics()
        XCTAssertEqual([full.width, full.height, full.knob], [36, 20, 14])
        XCTAssertEqual(full.inset, 3)
        XCTAssertEqual(full.travel, 16)
        let small = KitSwitchMetrics(compact: true)
        XCTAssertEqual([small.width, small.height, small.knob], [24, 14, 10])
        XCTAssertEqual(small.inset, 2)
        XCTAssertEqual(small.travel, 10)
    }

    func testCheckAndRadio() {
        XCTAssertEqual(Dim.Toggle.check, 16)
        XCTAssertEqual(Dim.Toggle.radio, 16)
        XCTAssertEqual(Dim.Toggle.checkRadius, 4)
    }

    func testFieldSizes() {
        XCTAssertEqual(KitFieldSize.allCases.map(\.height), [36, 28])
        XCTAssertEqual(KitFieldSize.allCases.map(\.text), [14, 12])
        XCTAssertEqual(Dim.Field.radius, 8)
        XCTAssertEqual(Dim.Field.line, 1)
    }

    func testDialogSizes() {
        XCTAssertEqual(KitDialogSize.allCases.map(\.width), [420, 480, 520, 680])
        XCTAssertEqual(Dim.Dialog.radius, 10)
        XCTAssertEqual(Dim.Dialog.pad, 20)
    }

    func testToastAndTooltip() {
        XCTAssertEqual(Dim.Toast.width, 416)
        XCTAssertEqual(Dim.Toast.radius, 10)
        XCTAssertEqual([Dim.Toast.padX, Dim.Toast.padY], [16, 14])
        XCTAssertEqual(Dim.Toast.close, 24)
        XCTAssertEqual(TooltipGate.delayMs, 600)
        var gate = TooltipGate()
        gate.enter(1000)
        XCTAssertNil(gate.visible(1599))
        XCTAssertEqual(gate.visible(1600), .hover)
    }

    func testPaletteAndKeycap() {
        XCTAssertEqual(Dim.PaletteBox.width, 660)
        XCTAssertEqual(Dim.PaletteBox.field, 48)
        XCTAssertEqual(Dim.PaletteBox.radius, 14)
        XCTAssertEqual([Dim.Keycap.height, Dim.Keycap.minWidth], [20, 24])
    }

    func testKeyHintSize() {
        let one = NSHostingView(rootView: KeyHint("a").environment(store()))
        XCTAssertEqual(one.fittingSize.height, 20, accuracy: 0.5)
        XCTAssertGreaterThanOrEqual(one.fittingSize.width, 24)
    }

    func testEmptyRing() {
        XCTAssertEqual(Dim.Empty.ring, 48)
        XCTAssertEqual(Dim.Empty.icon, 24)
        let host = NSHostingView(rootView: EmptyRing(icon: .search).environment(store()))
        XCTAssertEqual(host.fittingSize.width, 48, accuracy: 0.5)
        XCTAssertEqual(host.fittingSize.height, 48, accuracy: 0.5)
    }

    func testMenuMetrics() {
        XCTAssertEqual(KitMenuMetrics.width(content: 100), 176)
        XCTAssertEqual(KitMenuMetrics.width(content: 300), 312)
        XCTAssertEqual(KitMenuMetrics.height(rows: 3, separators: 1), 12 + 78 + 5)
        let entries = [MenuEntry(id: "a", title: "A", icon: .search) {}, MenuEntry(id: "b", title: "B", icon: .close) {}]
        let host = NSHostingView(rootView: KitMenuCard(entries: entries).environment(store()))
        XCTAssertGreaterThanOrEqual(host.fittingSize.width, 176)
        XCTAssertEqual(host.fittingSize.height, KitMenuMetrics.height(rows: 2, separators: 0), accuracy: 0.5)
    }
}
