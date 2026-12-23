import AppKit
import SwiftUI
import XCTest
@testable import OrreryUI

@MainActor
final class DialogLayerTests: XCTestCase {
    struct SelectDialog: View {
        let log: DialogFocusTests.Log
        @State var pick: String? = "a"

        var body: some View {
            DialogCard(.layouts, title: "T", dismiss: { log.dismissed += 1 }) {
                KitSelect("Branch", id: "t.sel", placeholder: "ph", options: [SelectOption("a", "Alpha"), SelectOption("b", "Beta")], selection: $pick)
                KitToggle("Dark", showsLabel: true, isOn: Binding(get: { log.checked }, set: { log.checked = $0 }))
            } footer: {
                KitButton("A") { log.pressed.append("a") }
            }
        }
    }

    struct Stacked: View {
        let log: DialogFocusTests.Log
        let palette: Bool
        @State var name = ""

        var body: some View {
            ZStack {
                DialogCard(.layouts, title: "Under", dismiss: {}) {
                    KitText("x", .body)
                } footer: {
                    KitButton("U1") {}
                    KitButton("U2") {}
                }
                if log.shown {
                    if palette {
                        CommandPalette(items: [], dismiss: { log.shown = false })
                    } else {
                        DialogCard(.layouts, title: "Over", dismiss: { log.shown = false }) {
                            KitText("y", .body)
                        } footer: {
                            KitButton("O1") {}
                            KitButton("O2") {}
                        }
                    }
                }
            }
        }
    }

    func testSelectAndSwitchAreTabStops() async throws {
        let log = DialogFocusTests.Log()
        let helper = DialogFocusTests()
        let r = try await helper.rig(SelectDialog(log: log))
        defer { r.window.orderOut(nil) }
        var seen: [String] = []
        for _ in 0..<3 {
            try await r.tab()
            seen += r.focused()
        }
        XCTAssertEqual(seen, ["Branch", "Dark", "A"])
    }

    func testTabStaysInTheTopDialog() async throws {
        let log = DialogFocusTests.Log()
        log.shown = false
        let r = try await DialogFocusTests().rig(Stacked(log: log, palette: false))
        defer { r.window.orderOut(nil) }
        log.shown = true
        try await r.settle()
        var seen: [String] = []
        for _ in 0..<3 {
            try await r.tab()
            seen += r.focused()
        }
        XCTAssertEqual(seen, ["O1", "O2", "O1"])
        log.shown = false
        try await r.settle()
        try await r.tab()
        XCTAssertTrue(["U1", "U2"].contains(r.focused().first ?? ""))
    }

    func testPaletteOverADialogKeepsTabAwayFromTheDialog() async throws {
        let log = DialogFocusTests.Log()
        log.shown = false
        let r = try await DialogFocusTests().rig(Stacked(log: log, palette: true))
        defer { r.window.orderOut(nil) }
        log.shown = true
        try await r.settle()
        for _ in 0..<2 {
            try await r.tab()
            XCTAssertTrue(r.editing)
        }
    }
}

@MainActor
final class DialogSelectMenuTests: XCTestCase {
    private final class Shown {
        var menus: [NSMenu] = []
    }

    func testSpaceReturnAndDownOpenTheMenuAndFocusStaysOnTheSelect() async throws {
        let log = DialogFocusTests.Log()
        let r = try await DialogFocusTests().rig(DialogLayerTests.SelectDialog(log: log))
        defer { r.window.orderOut(nil) }
        let shown = Shown()
        let real = KitSelect.present
        KitSelect.present = { menu, _, _ in shown.menus.append(menu) }
        defer { KitSelect.present = real }
        try await r.tab()
        XCTAssertEqual(r.focused(), ["Branch"])
        for (chars, code) in [(" ", UInt16(49)), ("\r", UInt16(36)), ("\u{F701}", UInt16(125))] {
            try await r.key(chars, code)
        }
        XCTAssertEqual(shown.menus.count, 3)
        XCTAssertEqual(shown.menus.first?.items.map(\.title), ["Alpha", "Beta"])
        XCTAssertEqual(shown.menus.first?.items.map(\.state), [.on, .off])
        let pick = try XCTUnwrap(shown.menus.last?.items.last)
        let target = try XCTUnwrap(pick.target as? NSObject)
        target.perform(pick.action, with: pick)
        try await r.settle()
        XCTAssertEqual(r.focused(), ["Branch"])
        try await r.key(" ", 49)
        XCTAssertEqual(shown.menus.last?.items.map(\.state), [.off, .on])
        XCTAssertEqual(log.dismissed, 0)
    }

    func testReturnElsewhereIsNotTakenByTheRing() async throws {
        let log = DialogFocusTests.Log()
        let r = try await DialogFocusTests().rig(DialogLayerTests.SelectDialog(log: log))
        defer { r.window.orderOut(nil) }
        let shown = Shown()
        let real = KitSelect.present
        KitSelect.present = { menu, _, _ in shown.menus.append(menu) }
        defer { KitSelect.present = real }
        try await r.tab()
        try await r.tab()
        try await r.key("\r", 36)
        XCTAssertEqual(shown.menus.count, 0)
        try await r.key(" ", 49)
        XCTAssertTrue(log.checked)
    }
}
