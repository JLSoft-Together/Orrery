import XCTest
import OrreryBridge
@testable import OrreryUI
@testable import FeatureFiles

@MainActor
final class LeaveTests: EditCase {
    func testOpeningAnotherFileWaitsForAnAnswer() async throws {
        let e = try await startEditing()
        type(e, "x")
        await model.open(dir + "/b.txt")
        XCTAssertEqual(e.leave, .open(dir + "/b.txt"))
        XCTAssertEqual(model.openPath, path)
        e.leaveCancel()
        XCTAssertNil(e.leave)
        XCTAssertTrue(model.edit === e && e.isDirty)
        await model.open(dir + "/b.txt")
        e.leaveSave()
        await until("moved") { self.model.openPath == self.dir + "/b.txt" && self.model.viewer == .text }
        XCTAssertEqual(TempDir.text(path), "one\ntwo\nx")
        XCTAssertNil(model.edit)
        XCTAssertEqual(model.lines.first?.text, "bee")
    }

    func testDiscardLeavesTheDiskAlone() async throws {
        let e = try await startEditing()
        type(e, "x")
        model.finishEdit()
        XCTAssertEqual(e.leave, .close)
        e.leaveDiscard()
        XCTAssertNil(model.edit)
        await until("viewer back") { self.model.viewer == .text }
        XCTAssertEqual(TempDir.text(path), "one\ntwo\n")
        XCTAssertEqual(disk.count("ccm:file-write"), 0)
    }

    func testSaveFailureAndConflictKeepTheFileOpen() async throws {
        let e = try await startEditing()
        type(e, "x")
        disk.force("ccm:file-write", .object(["ok": .bool(false), "error": .string("denied")]))
        var closed = false
        model.requestClose { closed = true }
        e.leaveSave()
        await until("failed") { e.note != nil }
        XCTAssertFalse(closed)
        XCTAssertEqual(e.leave, .tab)
        touch("theirs")
        await until("conflict") { e.isConflict }
        e.leaveSave()
        XCTAssertTrue(e.leaveBlocked)
        await settle()
        XCTAssertFalse(closed)
        XCTAssertTrue(e.isDirty)
        XCTAssertEqual(TempDir.text(path), "theirs")
        e.leaveDiscard()
        XCTAssertTrue(closed)
    }

    func testTypingDuringASaveAndCloseIsSavedToo() async throws {
        let e = try await startEditing()
        type(e, "x")
        var closed = false
        model.requestClose { closed = true }
        disk.hold("ccm:file-write")
        e.leaveSave()
        await until("parked") { self.disk.parkedCount("ccm:file-write") == 1 }
        type(e, "y")
        disk.release("ccm:file-write")
        await until("closed") { closed }
        XCTAssertEqual(TempDir.text(path), "one\ntwo\nxy")
    }

    func testCloseSavesByItselfWhenAutosaveIsOn() async throws {
        prefs = AutoSavePrefs(mode: "onWindowChange")
        let e = try await startEditing()
        type(e, "x")
        var closed = false
        model.requestClose { closed = true }
        await until("closed") { closed }
        XCTAssertEqual(TempDir.text(path), "one\ntwo\nx")
    }

    func testDirtyFilesAreReportedOnceAndAgainAfterALostCall() async throws {
        let e = try await startEditing()
        XCTAssertEqual(disk.count("ccm:editor-dirty"), 0)
        disk.cut("ccm:editor-dirty")
        type(e, "x")
        let lost = await desk.flush(timeout: .milliseconds(200))
        XCTAssertFalse(lost)
        disk.cut("ccm:editor-dirty", false)
        await until("retried") { self.disk.count("ccm:editor-dirty") >= 2 }
        let known = await desk.flush()
        XCTAssertTrue(known)
        XCTAssertEqual(disk.args("ccm:editor-dirty").last, [.array([.object(["path": .string(path), "name": .string("a.txt")])]), .bool(false)])
        let sent = disk.count("ccm:editor-dirty")
        type(e, "y")
        await settle()
        XCTAssertEqual(disk.count("ccm:editor-dirty"), sent)
        e.save()
        await until("cleared") { self.disk.args("ccm:editor-dirty").last?.first == .array([]) }
    }

    func testFlushGivesUpWhenTheCoreIsSilent() async throws {
        let e = try await startEditing()
        disk.hold("ccm:editor-dirty")
        type(e, "x")
        let ok = await desk.flush(timeout: .milliseconds(30))
        XCTAssertFalse(ok)
        disk.release("ccm:editor-dirty")
    }

    func testSaveAllAnswersOnceForEveryFile() async throws {
        let other = FilesModel(root: dir, source: LocalFileSource(), desk: desk)
        let a = try await startEditing()
        let b = try await startEditing(other, dir + "/b.txt")
        type(a, "x")
        type(b, "y")
        XCTAssertEqual(desk.dirtyCount, 2)
        XCTAssertEqual(desk.marks.count, 2)
        hub.emit(ChannelEvent(name: ChannelEventBridge.editorSaveAllEvent, payload: .number(7)))
        await until("answered") { self.disk.count("ccm:editor-save-reply") == 1 }
        XCTAssertEqual(disk.args("ccm:editor-save-reply"), [[.number(7), .bool(true)]])
        XCTAssertEqual(TempDir.text(path), "one\ntwo\nx")
        XCTAssertEqual(TempDir.text(dir + "/b.txt"), "beey")
        type(a, "z")
        type(b, "z")
        disk.force("ccm:file-write", .object(["ok": .bool(false), "error": .string("denied")]))
        hub.emit(ChannelEvent(name: ChannelEventBridge.editorSaveAllEvent, payload: .number(8)))
        await until("answered") { self.disk.count("ccm:editor-save-reply") == 2 }
        XCTAssertEqual(disk.args("ccm:editor-save-reply").last, [.number(8), .bool(false)])
        XCTAssertEqual(desk.dirtyCount, 1)
        other.close()
    }

    func testDraftFlushAnswersTrueOnlyOnceEveryDraftIsStored() async throws {
        let e = try await startEditing()
        hub.emit(ChannelEvent(name: ChannelEventBridge.editorDraftFlushEvent, payload: .number(1)))
        await until("clean") { self.disk.count("ccm:editor-save-reply") == 1 }
        type(e, "x")
        hub.emit(ChannelEvent(name: ChannelEventBridge.editorDraftFlushEvent, payload: .number(2)))
        await until("dirty") { self.disk.count("ccm:editor-save-reply") == 2 }
        XCTAssertEqual(disk.args("ccm:editor-save-reply"), [[.number(1), .bool(true)], [.number(2), .bool(true)]])
        XCTAssertEqual(disk.drafts.first?["text"]?.string, "one\ntwo\nx")
        XCTAssertEqual(disk.drafts.first?["exit"]?.bool, true)
    }
}
