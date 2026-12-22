import XCTest
import OrreryBridge
@testable import OrreryUI
@testable import FeatureFiles

@MainActor
final class AutoSaveTests: EditCase {
    private func writes() -> Int { disk.count("ccm:file-write") }

    func testEachModeAnswersOnlyItsOwnTrigger() {
        for t in AutoSaveTrigger.allCases {
            XCTAssertFalse(AutoSavePrefs(mode: "off").accepts(t))
            XCTAssertEqual(AutoSavePrefs(mode: "afterDelay").accepts(t), t == .delay)
            XCTAssertEqual(AutoSavePrefs(mode: "onFocusChange").accepts(t), t != .delay)
            XCTAssertEqual(AutoSavePrefs(mode: "onWindowChange").accepts(t), t == .window)
        }
    }

    func testOffNeverSaves() async throws {
        let e = try await startEditing()
        type(e, "x")
        e.editor.onBlur()
        e.editor.onWindowResign()
        await settle()
        XCTAssertFalse(e.autosaveArmed)
        XCTAssertEqual(writes(), 0)
        XCTAssertTrue(e.isDirty)
    }

    func testDelaySavesOnceTypingStopsAndSaysAuto() async throws {
        prefs = AutoSavePrefs(mode: "afterDelay", delayMs: 60)
        let e = try await startEditing()
        type(e, "x")
        try await Task.sleep(for: .milliseconds(20))
        type(e, "y")
        XCTAssertEqual(writes(), 0)
        await until("saved") { !e.isDirty }
        XCTAssertEqual(writes(), 1)
        XCTAssertEqual(disk.args("ccm:file-write").first?.first?["auto"]?.bool, true)
        XCTAssertEqual(TempDir.text(path), "one\ntwo\nxy")
    }

    func testFocusAndWindowModes() async throws {
        prefs = AutoSavePrefs(mode: "onFocusChange")
        let e = try await startEditing()
        type(e, "x")
        e.editor.onBlur()
        await until("blur") { !e.isDirty }
        type(e, "y")
        e.editor.onWindowResign()
        await until("window") { !e.isDirty }
        prefs = AutoSavePrefs(mode: "onWindowChange")
        type(e, "z")
        e.editor.onBlur()
        await settle()
        XCTAssertTrue(e.isDirty)
        e.editor.onWindowResign()
        await until("window only") { !e.isDirty }
        XCTAssertEqual(writes(), 3)
    }

    func testComposingPutsTheSaveOff() async throws {
        prefs = AutoSavePrefs(mode: "onFocusChange", delayMs: 20)
        let e = try await startEditing()
        type(e, "x")
        var composing = true
        e.composing = { composing }
        e.editor.onBlur()
        try await Task.sleep(for: .milliseconds(60))
        XCTAssertEqual(writes(), 0)
        composing = false
        await until("saved after composing") { !e.isDirty }
        XCTAssertEqual(writes(), 1)
    }

    func testMarkedTextCountsAsComposing() async throws {
        let e = try await startEditing()
        XCTAssertFalse(e.composing())
        e.editor.core.textView.setMarkedText("ệ", selectedRange: NSRange(location: 1, length: 0), replacementRange: NSRange(location: 0, length: 0))
        XCTAssertTrue(e.composing())
        e.editor.core.textView.unmarkText()
        XCTAssertFalse(e.composing())
    }

    func testConflictAndPendingQuestionsHoldTheSave() async throws {
        prefs = AutoSavePrefs(mode: "onFocusChange")
        let e = try await startEditing()
        type(e, "x")
        e.guardLeave(.close)
        e.editor.onBlur()
        await settle()
        XCTAssertEqual(writes(), 0)
        e.leaveCancel()
        touch("theirs")
        await until("conflict") { e.isConflict }
        e.editor.onBlur()
        e.askKeep()
        e.editor.onBlur()
        await settle()
        XCTAssertEqual(writes(), 0)
        XCTAssertEqual(TempDir.text(path), "theirs")
    }

    func testAFailedSaveIsNotRepeatedExceptOnceWhenBusy() async throws {
        prefs = AutoSavePrefs(mode: "onFocusChange")
        let e = try await startEditing()
        let busy = JSONValue.object(["ok": .bool(false), "error": .string("busy")])
        type(e, "x")
        disk.force("ccm:file-write", busy, busy)
        for n in [1, 2, 2] {
            e.editor.onBlur()
            await settle()
            XCTAssertEqual(writes(), n)
        }
        XCTAssertTrue(e.isDirty)
        disk.force("ccm:file-write", .object(["ok": .bool(false), "error": .string("denied")]))
        type(e, "y")
        e.save()
        await until("denied") { e.note == .failed("files.edit.err.denied") }
        e.editor.onBlur()
        await settle()
        XCTAssertEqual(writes(), 3)
    }
}
