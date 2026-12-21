import XCTest
import OrreryBridge
@testable import FeatureTerminal

@MainActor
final class FreqCommandsTests: XCTestCase {
    private let id: @Sendable (String) -> String = { $0.replacingOccurrences(of: "secretvalue", with: "****") }

    nonisolated private static func reply(_ cmds: [String]) -> JSONValue {
        .array(cmds.enumerated().map { i, c in .object(["cmd": .string(c), "code": .number(0), "ms": .number(1), "at": .number(Double(100 - i))]) })
    }

    private func entries(_ cmds: [String]) -> [CmdHistEntry] {
        CmdHistRules.parse(Self.reply(cmds), mask: { $0 })
    }

    func testChipRulesRejectTrivialSecretLongAndMultiline() {
        XCTAssertTrue(FreqRules.isChip("npm test", mask: id))
        XCTAssertFalse(FreqRules.isChip("cd src", mask: id))
        XCTAssertFalse(FreqRules.isChip("ls", mask: id))
        XCTAssertFalse(FreqRules.isChip("export API_KEY=abc", mask: id))
        XCTAssertFalse(FreqRules.isChip("curl secretvalue", mask: id))
        XCTAssertFalse(FreqRules.isChip(String(repeating: "a", count: 201), mask: id))
        XCTAssertFalse(FreqRules.isChip("a\nb", mask: id))
    }

    func testRankCountsMinTwoAndOrdersByCountThenRecency() {
        let items = entries(["git status", "npm test", "git status", "npm test", "npm test", "make", "cd x"])
        let chips = FreqRules.rank(items, prefs: FreqPrefs(), mask: id)
        XCTAssertEqual(chips.map(\.cmd), ["npm test", "git status"])
        XCTAssertEqual(chips.map(\.count), [3, 2])
    }

    func testPinsComeFirstHiddenAreDropped() {
        let items = entries(["a b", "a b", "c d", "c d", "e f"])
        let prefs = FreqPrefs(pins: ["e f"], hidden: ["a b"])
        let chips = FreqRules.rank(items, prefs: prefs, mask: id)
        XCTAssertEqual(chips.map(\.cmd), ["e f", "c d"])
        XCTAssertTrue(chips[0].pinned)
    }

    func testTogglePinUnhidesAndHideUnpins() {
        var p = FreqRules.hide(FreqPrefs(), "x y", mask: id)
        XCTAssertEqual(p.hidden, ["x y"])
        p = FreqRules.togglePin(p, "x y", mask: id)
        XCTAssertEqual(p.pins, ["x y"])
        XCTAssertTrue(p.hidden.isEmpty)
        p = FreqRules.hide(p, "x y", mask: id)
        XCTAssertTrue(p.pins.isEmpty)
        XCTAssertEqual(FreqRules.clearHidden(p).hidden, [])
    }

    func testStoreRoundTripDropsEmptyProject() {
        let raw = FreqRules.encode([:], project: "/p", prefs: FreqPrefs(pins: ["a b"], hidden: ["c d"]), mask: id)
        let store = FreqRules.parseStore(raw, mask: id)
        XCTAssertEqual(store["/p"], FreqPrefs(pins: ["a b"], hidden: ["c d"]))
        let cleared = FreqRules.encode(store, project: "/p", prefs: FreqPrefs(), mask: id)
        XCTAssertTrue(FreqRules.parseStore(cleared, mask: id).isEmpty)
        XCTAssertTrue(FreqRules.parseStore("{bad", mask: id).isEmpty)
    }

    func testModelLoadsPinsPersistsAndRestores() async {
        var saved: String?
        let model = FreqCommandsModel(cwd: "/p", mask: id, read: { saved }, write: { saved = $0 }, fetch: { _ in .success(Self.reply(["a b", "a b", "c d"])) })
        await model.load()
        XCTAssertEqual(model.chips.map(\.cmd), ["a b"])
        model.togglePin("c d")
        XCTAssertEqual(model.chips.map(\.cmd), ["c d", "a b"])
        model.hide("a b")
        XCTAssertEqual(model.hiddenCount, 1)
        XCTAssertEqual(model.chips.map(\.cmd), ["c d"])
        let again = FreqCommandsModel(cwd: "/p", mask: id, read: { saved }, write: { saved = $0 }, fetch: { _ in .success(Self.reply(["a b", "a b", "c d"])) })
        await again.load()
        XCTAssertEqual(again.chips.map(\.cmd), ["c d"])
        again.showHidden()
        XCTAssertEqual(again.chips.map(\.cmd), ["c d", "a b"])
    }

    func testNoProjectHasNoStrip() async {
        let model = FreqCommandsModel(cwd: nil, fetch: { _ in .success(.array([])) })
        await model.load()
        XCTAssertFalse(model.stripVisible)
    }

    func testRunnableOnlySingleLines() {
        XCTAssertEqual(CmdHistRules.runnable("  git status \n"), "git status")
        XCTAssertNil(CmdHistRules.runnable("echo a\necho b"))
        XCTAssertNil(CmdHistRules.runnable("  \n"))
        XCTAssertEqual(CmdHistRules.runnable("ls\u{1b}[A"), "ls[A")
    }

    func testRemoveIsTwoStepAndRollsBackOnFailure() async {
        let rows = Self.reply(["a", "b", "c"])
        let model = CmdHistModel(cwd: "/p", remove: { _, _ in false }, fetch: { _ in .success(rows) })
        await model.load()
        let target = model.items[1]
        model.requestRemove(target)
        XCTAssertEqual(model.armed, target.id)
        XCTAssertEqual(model.items.count, 3)
        await model.remove(target)
        XCTAssertTrue(model.removeFailed)
        XCTAssertEqual(model.items.map(\.cmd), ["a", "b", "c"])
    }

    func testRemoveSendsRawEntryAndDropsRow() async {
        final class Box: @unchecked Sendable { var got: [UInt64] = [] }
        let box = Box()
        let model = CmdHistModel(cwd: "/p", remove: { _, e in box.got.append(e.at); return true }, fetch: { _ in .success(Self.reply(["a", "b"])) })
        await model.load()
        let first = model.items[0]
        await model.remove(first)
        XCTAssertEqual(box.got, [first.at])
        XCTAssertEqual(model.items.map(\.cmd), ["b"])
        XCTAssertFalse(model.removeFailed)
    }

    func testArmedClearsWhenSelectionMoves() async {
        let model = CmdHistModel(cwd: "/p", fetch: { _ in .success(Self.reply(["a", "b"])) })
        await model.load()
        model.requestRemove(model.items[0])
        XCTAssertNotNil(model.armed)
        model.move(1)
        XCTAssertNil(model.armed)
    }
}
