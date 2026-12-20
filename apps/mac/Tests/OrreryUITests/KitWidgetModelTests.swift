import XCTest
import AppKit
@testable import OrreryUI

final class KitWidgetModelTests: XCTestCase {
    func testKitIdsMatchWindowsConvention() {
        XCTAssertEqual(KitID.make("button", "save"), "kit.button.save")
        XCTAssertEqual(KitID.part("dialog", "quit", "ok"), "kit.dialog.quit.ok")
        XCTAssertEqual(KitID.make("tooltip", "x"), "kit.tooltip.x")
    }

    func testToggleKinds() {
        var cb = ToggleModel(.checkbox, .mixed)
        XCTAssertTrue(cb.toggle())
        XCTAssertEqual(cb.state, .on)
        XCTAssertTrue(cb.toggle())
        XCTAssertEqual(cb.state, .off)
        var radio = ToggleModel(.radio, .on)
        XCTAssertFalse(radio.toggle())
        var off = ToggleModel(.sw, .off, disabled: true)
        XCTAssertFalse(off.toggle())
        XCTAssertEqual(ToggleKind.sw.role, "switch")
        XCTAssertEqual(ToggleKind.radio.role, "radio")
    }

    func testSliderSnapKeysAndFraction() {
        var s = SliderModel(min: 0, max: 100, step: 5, value: 52)
        XCTAssertEqual(s.value, 50)
        XCTAssertEqual(s.fraction, 0.5, accuracy: 1e-9)
        XCTAssertTrue(s.key(.right))
        XCTAssertEqual(s.value, 55)
        XCTAssertTrue(s.key(.left, shift: true))
        XCTAssertEqual(s.value, 5)
        XCTAssertTrue(s.key(.end))
        XCTAssertEqual(s.value, 100)
        XCTAssertFalse(s.key(.up))
        XCTAssertTrue(s.key(.home))
        XCTAssertEqual(s.value, 0)
        var d = SliderModel(min: 0, max: 10, step: 1, value: 3, disabled: true)
        XCTAssertFalse(d.set(8))
        XCTAssertEqual(SliderModel(min: 0, max: 10, step: 3, value: 99).value, 9)
    }

    func testSelectOpenMoveCommitSkipsDisabled() {
        var m = SelectModel(options: [SelectOption("a", "Alpha"), SelectOption("b", "Beta", disabled: true), SelectOption("c", "Gamma")], selected: 0)
        m.open()
        XCTAssertEqual(m.active, 0)
        XCTAssertTrue(m.moveActive(1))
        XCTAssertEqual(m.active, 2)
        XCTAssertTrue(m.moveActive(1))
        XCTAssertEqual(m.active, 0)
        m.edge(last: true)
        XCTAssertEqual(m.commit(), 2)
        XCTAssertFalse(m.isOpen)
        XCTAssertEqual(m.selectedLabel, "Gamma")
    }

    func testSelectTypeaheadAndFilter() {
        var m = SelectModel(options: [SelectOption("a", "Apple"), SelectOption("b", "Banana"), SelectOption("c", "Blueberry")], selected: 0)
        m.typeChar("b", nowMs: 1000)
        XCTAssertEqual(m.selected, 1)
        m.typeChar("l", nowMs: 1100)
        XCTAssertEqual(m.selected, 2)
        m.typeChar("a", nowMs: 5000)
        XCTAssertEqual(m.selected, 0)
        var f = SelectModel(options: m.options, selected: nil, searchable: true)
        f.open()
        f.typeChar("n", nowMs: 0)
        XCTAssertEqual(f.visible, [1])
        f.typeChar("z", nowMs: 0)
        XCTAssertTrue(f.noResults)
        XCTAssertNil(f.commit())
        f.backspace()
        XCTAssertEqual(f.commit(), 1)
    }

    func testTooltipGate() {
        var g = TooltipGate()
        XCTAssertNil(g.visible(0))
        g.enter(100)
        XCTAssertNil(g.visible(699))
        XCTAssertEqual(g.visible(700), .hover)
        g.leave()
        XCTAssertNil(g.visible(900))
        g.focus(keyboard: true)
        XCTAssertEqual(g.visible(0), .focus)
        g.blur()
        XCTAssertNil(g.visible(0))
        XCTAssertEqual(TooltipGate.delayMs, 600)
        XCTAssertEqual(TooltipText.description("Close", keys: "⌘W"), "Close, ⌘W")
        XCTAssertEqual(TooltipText.description("Close", keys: nil), "Close")
    }

    func testSegmentedSkipsDisabledAndWraps() {
        var m = SegmentedModel(count: 4, selected: 0, disabled: [1])
        XCTAssertTrue(m.key(.right))
        XCTAssertEqual(m.selected, 2)
        XCTAssertTrue(m.key(.left))
        XCTAssertEqual(m.selected, 0)
        XCTAssertTrue(m.key(.left))
        XCTAssertEqual(m.selected, 3)
        XCTAssertTrue(m.key(.home))
        XCTAssertEqual(m.selected, 0)
        XCTAssertFalse(m.select(1))
        var all = SegmentedModel(count: 2, selected: 0, disabled: [1])
        XCTAssertFalse(all.key(.right))
    }

    func testTreeKeysAndRows() {
        let roots = [
            KitTreeNode("src", "src", children: [KitTreeNode("a", "a.rs"), KitTreeNode("lib", "lib", children: [KitTreeNode("b", "b.rs")])]),
            KitTreeNode("readme", "README"),
        ]
        var t = TreeModel(roots: roots)
        XCTAssertEqual(t.rows.map(\.node.id), ["src", "readme"])
        XCTAssertEqual(t.key(.down), .select("src"))
        t.apply(.select("src"))
        XCTAssertEqual(t.key(.right), .expand("src"))
        t.apply(.expand("src"))
        XCTAssertEqual(t.rows.map(\.node.id), ["src", "a", "lib", "readme"])
        XCTAssertEqual(t.key(.right), .select("a"))
        t.apply(.select("a"))
        XCTAssertEqual(t.key(.left), .select("src"))
        XCTAssertNil(t.key(.right))
        t.apply(.select("src"))
        XCTAssertEqual(t.key(.left), .collapse("src"))
        t.apply(.collapse("src"))
        XCTAssertEqual(t.rows.first { $0.node.id == "a" }?.depth, nil)
        t.apply(.expand("src"))
        XCTAssertEqual(t.rows.first { $0.node.id == "a" }?.depth, 1)
        t.apply(.select("readme"))
        XCTAssertEqual(t.key(.down), .select("readme"))
        XCTAssertEqual(t.key(.home), .select("src"))
        XCTAssertEqual(t.key(.end), .select("readme"))
    }

    func testTabOrder() {
        let ids = ["a", "b", "c", "d"]
        XCTAssertEqual(TabOrder.move(ids, id: "a", to: 2), ["b", "c", "a", "d"])
        XCTAssertEqual(TabOrder.shift(ids, id: "d", by: -1), ["a", "b", "d", "c"])
        XCTAssertEqual(TabOrder.shift(ids, id: "a", by: -1), ids)
        XCTAssertEqual(TabOrder.shift(ids, id: "d", by: 1), ids)
        XCTAssertEqual(TabOrder.drop(ids, dragged: "d", onto: "b"), ["a", "d", "b", "c"])
        XCTAssertEqual(TabOrder.drop(ids, dragged: "a", onto: "c"), ["b", "c", "a", "d"])
        XCTAssertEqual(TabOrder.drop(ids, dragged: "a", onto: "a"), ids)
        XCTAssertEqual(TabOrder.parse(TabOrder.payload("x")), "x")
        XCTAssertNil(TabOrder.parse("other"))
    }

    func testHSVRoundTripAndHex() {
        let red = HSVColor(hex: "#ff0000")
        XCTAssertEqual(red?.h, 0)
        XCTAssertEqual(red?.s, 1)
        XCTAssertEqual(red?.hex, "#ff0000")
        for hex in ["#3b82f6", "#10b981", "#8b5cf6", "#ffffff", "#000000", "#808080"] {
            XCTAssertEqual(HSVColor(hex: hex)?.hex, hex)
        }
        XCTAssertEqual(HSVColor(hex: "abc")?.hex, "#aabbcc")
        XCTAssertNil(HSVColor(hex: "#12"))
        XCTAssertNil(HSVColor(hex: "#gggggg"))
        XCTAssertEqual(HSVColor(h: 400, s: 2, v: -1), HSVColor(h: 360, s: 1, v: 0))
    }

    func testKeyChordAndCaptureModel() {
        XCTAssertEqual(KeyChord.shortcut(keyCode: 40, characters: "K", flags: [.command]), Shortcut("k", .command))
        XCTAssertEqual(KeyChord.shortcut(keyCode: 36, characters: "\r", flags: [.command, .shift]), Shortcut("↩", [.command, .shift]))
        XCTAssertNil(KeyChord.shortcut(keyCode: 55, characters: "", flags: [.command]))
        XCTAssertTrue(KeyChord.isCancel(keyCode: 53, flags: []))
        XCTAssertFalse(KeyChord.isCancel(keyCode: 53, flags: [.command]))
        var m = KeyCaptureModel()
        m.start()
        XCTAssertEqual(m.state, .recording)
        m.capture(Shortcut("q", .command), reserved: { _ in "system" }, conflict: { _ in nil })
        XCTAssertEqual(m.state, .blocked("system"))
        XCTAssertNil(m.value)
        m.capture(Shortcut("k", .command), reserved: { _ in nil }, conflict: { _ in "palette" })
        XCTAssertEqual(m.state, .conflict("palette"))
        m.capture(Shortcut("j", .command), reserved: { _ in nil }, conflict: { _ in nil })
        XCTAssertEqual(m.state, .idle)
        XCTAssertEqual(m.value, Shortcut("j", .command))
    }

    func testTextAreaHeightClamps() {
        XCTAssertEqual(TextAreaMetrics.height(content: 0, lineHeight: 16, inset: 6, minLines: 2, maxLines: 6), 44)
        XCTAssertEqual(TextAreaMetrics.height(content: 48, lineHeight: 16, inset: 6, minLines: 2, maxLines: 6), 60)
        XCTAssertEqual(TextAreaMetrics.height(content: 999, lineHeight: 16, inset: 6, minLines: 2, maxLines: 6), 108)
    }

    func testSmallModels() {
        var c = ImageCompareModel()
        c.set(x: 30, width: 120)
        XCTAssertEqual(c.percent, 25)
        c.nudge(2)
        XCTAssertEqual(c.fraction, 1)
        XCTAssertEqual(WizardPhase.of(0, current: 1), .done)
        XCTAssertEqual(WizardPhase.of(1, current: 1), .current)
        XCTAssertEqual(WizardPhase.of(2, current: 1), .todo)
        XCTAssertTrue(ZoomHudModel.isVisible(shownAt: 0, now: 1199))
        XCTAssertFalse(ZoomHudModel.isVisible(shownAt: 0, now: 1200))
        XCTAssertFalse(ZoomHudModel.isVisible(shownAt: nil, now: 0))
    }

    @MainActor
    func testNewStringKeysHaveBothLanguages() {
        let keys = ["control.on", "control.mixed", "select.noResults", "tab.moveLeft", "wizard.step", "keycapture.conflict", "color.padValue", "imagecompare.onion"]
        for key in keys {
            L.language = .en
            let en = L.s(key)
            L.language = .vi
            let vi = L.s(key)
            XCTAssertNotEqual(en, key, key)
            XCTAssertNotEqual(vi, key, key)
            XCTAssertNotEqual(en, vi, key)
        }
        L.language = .en
        XCTAssertEqual(L.f("wizard.step", 2, 4, "Sign in"), "Step 2 of 4: Sign in")
        XCTAssertEqual(L.f("zoom.label", 125), "Zoom 125%")
    }
}
