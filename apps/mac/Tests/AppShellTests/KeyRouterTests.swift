import AppKit
import OrreryUI
import XCTest
@testable import AppShell

@MainActor
final class KeyRouterTests: XCTestCase {
    let idle = KeyContext()

    func decide(_ s: Shortcut?, code: UInt16 = 0, _ ctx: KeyContext = KeyContext(), menu: Set<Shortcut> = []) -> KeyDecision {
        KeyRouter.decide(s, keyCode: code, ctx: ctx, menuChords: menu)
    }

    func testCtrlTabOpensOverviewAndShiftReverses() {
        XCTAssertEqual(decide(Shortcut("\t", .control), code: 48), .overview(reverse: false))
        XCTAssertEqual(decide(Shortcut("\t", [.control, .shift]), code: 48), .overview(reverse: true))
        XCTAssertEqual(decide(Shortcut("\t", [.control, .command]), code: 48), .pass)
    }

    func testMenuChordAlwaysPassesToMenu() {
        let s = Shortcut("k", .command)
        XCTAssertEqual(decide(s, menu: [s]), .pass)
        XCTAssertEqual(decide(s), .command(.palette))
    }

    func testCaptureModeNeverMatches() {
        XCTAssertEqual(decide(Shortcut("k", .command), KeyContext(capturing: true)), .pass)
        XCTAssertEqual(decide(Shortcut("\t", .control), code: 48, KeyContext(capturing: true)), .pass)
    }

    func testTerminalKeepsNonCommandChords() {
        let term = KeyContext(terminalFocused: true)
        XCTAssertEqual(decide(Shortcut(".", .control), term), .pass)
        XCTAssertEqual(decide(Shortcut("`", .control), term), .pass)
        XCTAssertEqual(decide(Shortcut("k", .command), term), .command(.palette))
        XCTAssertEqual(decide(Shortcut(".", .control), idle), .command(.toggleChat))
    }

    func testModalSwallowsNothingAndUnknownPasses() {
        XCTAssertEqual(decide(Shortcut("k", .command), KeyContext(modalOpen: true)), .pass)
        XCTAssertEqual(decide(Shortcut("z", [.command, .option, .control])), .pass)
        XCTAssertEqual(decide(nil), .pass)
    }

    func testMenuShortcutsReadsKeyEquivalentsRecursively() {
        let main = NSMenu()
        let top = NSMenuItem(title: "File", action: nil, keyEquivalent: "")
        let sub = NSMenu()
        let item = NSMenuItem(title: "New", action: nil, keyEquivalent: "N")
        item.keyEquivalentModifierMask = [.command, .shift]
        sub.addItem(item)
        top.submenu = sub
        main.addItem(top)
        XCTAssertEqual(KeyMonitor.menuShortcuts(main), [Shortcut("n", [.command, .shift])])
        XCTAssertEqual(KeyMonitor.menuShortcuts(nil), [])
    }

    func testFlagsChangedReleasesModifiersAndNeverConsumes() {
        var control = 0, mods = 0
        let m = KeyMonitor(context: { KeyContext() }, menuChords: { [] }, controlReleased: { control += 1 }, modifiersReleased: { mods += 1 }, overview: { _ in }, command: { _ in })
        XCTAssertFalse(m.handle(flags: [], flagsChanged: true, keyCode: 59, characters: nil))
        XCTAssertEqual(control, 1)
        XCTAssertEqual(mods, 1)
        XCTAssertFalse(m.handle(flags: [.control, .option], flagsChanged: true, keyCode: 59, characters: nil))
        XCTAssertEqual(control, 1)
        XCTAssertEqual(mods, 1)
    }

    func testHandleDispatchesOverviewAndCommand() {
        var got: [String] = []
        let m = KeyMonitor(context: { KeyContext() }, menuChords: { [] }, controlReleased: {}, modifiersReleased: {}, overview: { got.append("ov\($0)") }, command: { got.append($0.rawValue) })
        XCTAssertTrue(m.handle(flags: [.control], flagsChanged: false, keyCode: 48, characters: "\t"))
        XCTAssertTrue(m.handle(flags: [.command], flagsChanged: false, keyCode: 40, characters: "k"))
        XCTAssertFalse(m.handle(flags: [], flagsChanged: false, keyCode: 0, characters: "a"))
        XCTAssertEqual(got, ["ovfalse", "palette"])
    }
}

@MainActor
final class KeyRouterToastEscapeTests: XCTestCase {
    func decide(_ ctx: KeyContext, _ s: Shortcut? = Shortcut("\u{1b}", [])) -> KeyDecision {
        KeyRouter.decide(s, keyCode: 53, ctx: ctx, menuChords: [])
    }

    func testEscapeClosesTopToastOnlyWhenFocusIsFree() {
        XCTAssertEqual(decide(KeyContext(toastOpen: true)), .dismissToast)
        XCTAssertEqual(decide(KeyContext(toastOpen: true), nil), .dismissToast)
        XCTAssertEqual(decide(KeyContext()), .pass)
        XCTAssertEqual(decide(KeyContext(capturing: true, toastOpen: true)), .pass)
        XCTAssertEqual(decide(KeyContext(terminalFocused: true, toastOpen: true)), .pass)
        XCTAssertEqual(decide(KeyContext(modalOpen: true, toastOpen: true)), .pass)
        XCTAssertEqual(decide(KeyContext(toastOpen: true), Shortcut("\u{1b}", .shift)), .pass)
    }

    func testMonitorRunsDismissToast() {
        var closed = 0
        let m = KeyMonitor(context: { KeyContext(toastOpen: true) }, menuChords: { [] }, controlReleased: {}, modifiersReleased: {}, overview: { _ in }, command: { _ in }, dismissToast: { closed += 1 })
        XCTAssertTrue(m.handle(flags: [], flagsChanged: false, keyCode: 53, characters: "\u{1b}"))
        XCTAssertEqual(closed, 1)
    }
}
