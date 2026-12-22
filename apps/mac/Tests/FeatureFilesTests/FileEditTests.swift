import XCTest
import OrreryBridge
@testable import OrreryUI
@testable import FeatureFiles

@MainActor
final class FileEditTests: EditCase {
    func testSaveWritesWithTheKnownMtimeAndTurnsClean() async throws {
        let e = try await startEditing()
        XCTAssertFalse(e.isDirty)
        XCTAssertFalse(e.canSave)
        type(e, "three")
        XCTAssertTrue(e.isDirty)
        e.save()
        XCTAssertTrue(e.state.saving)
        await until("saved") { !e.isDirty }
        XCTAssertEqual(TempDir.text(path), "one\ntwo\nthree")
        let sent = try XCTUnwrap(disk.args("ccm:file-write").first?.first)
        XCTAssertEqual(sent["expectedMtime"]?.number, 1_700_000_000_000)
        XCTAssertNil(sent["auto"])
        type(e, "!")
        e.save()
        await until("second save") { !e.isDirty }
        XCTAssertEqual(TempDir.text(path), "one\ntwo\nthree!")
        XCTAssertNil(e.note)
    }

    func testTypingWhileSavingStaysDirty() async throws {
        let e = try await startEditing()
        type(e, "x")
        disk.hold("ccm:file-write")
        e.save()
        await until("parked") { self.disk.parkedCount("ccm:file-write") == 1 }
        type(e, "y")
        e.save()
        disk.release("ccm:file-write")
        await until("done") { !e.state.saving }
        XCTAssertTrue(e.isDirty)
        XCTAssertEqual(TempDir.text(path), "one\ntwo\nx")
        XCTAssertEqual(disk.count("ccm:file-write"), 1)
        e.save()
        await until("clean") { !e.isDirty }
        XCTAssertEqual(TempDir.text(path), "one\ntwo\nxy")
    }

    func testUndoAfterASaveIsDirtyAgain() async throws {
        let e = try await startEditing()
        type(e, "x")
        e.save()
        await until("clean") { !e.isDirty }
        e.editor.core.textView.undo(nil)
        XCTAssertEqual(e.editor.text, "one\ntwo\n")
        XCTAssertTrue(e.isDirty)
        e.save()
        await until("clean") { !e.isDirty }
        e.editor.core.textView.redo(nil)
        XCTAssertTrue(e.isDirty)
    }

    func testEveryWriteErrorHasItsOwnTextAndKeepsTheEdits() async throws {
        let e = try await startEditing()
        type(e, "x")
        let table = [
            "denied": "files.edit.err.denied", "too-large": "files.edit.err.large", "encoding": "files.edit.err.encoding",
            "busy": "files.edit.err.busy", "failed": "files.edit.err.failed", "history": "files.edit.err.failed",
        ]
        for (code, key) in table {
            disk.force("ccm:file-write", .object(["ok": .bool(false), "error": .string(code)]))
            e.save()
            await until(code) { !e.state.saving }
            XCTAssertEqual(e.note, .failed(key), code)
            XCTAssertTrue(e.isDirty && e.state.failed)
            XCTAssertEqual(EditStateLook.of(e.state, note: e.note).key, "files.edit.state.failed")
            XCTAssertNotEqual(L.s(key), key)
        }
        disk.cut("ccm:file-write")
        e.save()
        await until("cut") { !e.state.saving }
        XCTAssertEqual(e.note, .failed("files.edit.err.failed"))
        disk.cut("ccm:file-write", false)
        type(e, "y")
        XCTAssertNil(e.note)
        e.save()
        await until("clean") { !e.isDirty }
        XCTAssertEqual(TempDir.text(path), "one\ntwo\nxy")
    }

    func testOutsideChangeReloadsACleanFileAndKeepsTheCaret() async throws {
        let e = try await startEditing()
        e.editor.setCaret(5)
        touch("ONE\nTWO\nTHREE\n")
        await until("reloaded") { e.editor.text == "ONE\nTWO\nTHREE\n" }
        XCTAssertEqual(e.editor.caret, 5)
        XCTAssertFalse(e.isDirty)
        XCTAssertNil(e.note)
        type(e, "x")
        e.save()
        await until("saved") { !e.isDirty }
        XCTAssertEqual(TempDir.text(path), "ONE\nTWO\nTHREE\nx")
        changed("other.txt")
        let reads = disk.count("ccm:read-file")
        await settle()
        XCTAssertEqual(disk.count("ccm:read-file"), reads)
    }

    func testOutsideChangeWhileDirtyIsAConflictAndReloadNeedsAConfirm() async throws {
        let e = try await startEditing()
        type(e, "mine")
        touch("theirs")
        await until("conflict") { e.isConflict }
        XCTAssertEqual(e.editor.text, "one\ntwo\nmine")
        XCTAssertFalse(e.canSave)
        e.save()
        await settle()
        XCTAssertEqual(disk.count("ccm:file-write"), 0)
        e.askReload()
        XCTAssertEqual(e.confirm, .reload)
        e.cancelConfirm()
        XCTAssertTrue(e.isConflict)
        XCTAssertEqual(e.editor.text, "one\ntwo\nmine")
        e.askReload()
        e.acceptConfirm()
        await until("reloaded") { e.editor.text == "theirs" }
        XCTAssertFalse(e.isDirty)
        XCTAssertNil(e.note)
    }

    func testTypingWhileAConfirmedReloadIsReadingKeepsTheNewText() async throws {
        let e = try await startEditing()
        type(e, "mine")
        touch("theirs")
        await until("conflict") { e.isConflict }
        disk.hold("ccm:read-file")
        e.askReload()
        e.acceptConfirm()
        await until("parked") { self.disk.parkedCount("ccm:read-file") == 1 }
        type(e, "+")
        disk.release("ccm:read-file")
        await settle()
        XCTAssertEqual(e.editor.text, "one\ntwo\nmine+")
        XCTAssertTrue(e.isDirty && e.isConflict)
    }

    func testOverwriteUsesTheNewMtime() async throws {
        let e = try await startEditing()
        type(e, "mine")
        TempDir.put(path, "theirs", at: 1_700_000_100_000)
        e.save()
        await until("conflict") { e.isConflict }
        XCTAssertEqual(TempDir.text(path), "theirs")
        e.askKeep()
        XCTAssertEqual(e.confirm, .keep(1_700_000_100_000))
        e.acceptConfirm()
        await until("clean") { !e.isDirty }
        XCTAssertEqual(TempDir.text(path), "one\ntwo\nmine")
        XCTAssertEqual(disk.args("ccm:file-write").last?.first?["expectedMtime"]?.number, 1_700_000_100_000)
    }

    func testMissingFileCanBeSavedAgain() async throws {
        let e = try await startEditing()
        type(e, "x")
        try FileManager.default.removeItem(atPath: path)
        changed()
        await until("gone") { e.note == .gone }
        XCTAssertEqual(e.editor.text, "one\ntwo\nx")
        XCTAssertTrue(e.canSave)
        e.save()
        await until("back") { !e.isDirty }
        XCTAssertNil(e.note)
        XCTAssertEqual(TempDir.text(path), "one\ntwo\nx")
        XCTAssertNil(disk.args("ccm:file-write").last?.first?["expectedMtime"])
    }

    func testAWriteToAMissingFileOffersSaveAgainAndAFileThatCameBackIsAConflict() async throws {
        let e = try await startEditing()
        type(e, "x")
        try FileManager.default.removeItem(atPath: path)
        e.save()
        await until("gone") { e.note == .gone }
        TempDir.put(path, "someone else", at: 1_700_000_200_000)
        e.save()
        await until("conflict") { e.isConflict }
        XCTAssertEqual(TempDir.text(path), "someone else")
        XCTAssertEqual(e.editor.text, "one\ntwo\nx")
    }

    func testALateReadFromBeforeASaveIsDropped() async throws {
        let e = try await startEditing()
        disk.hold("ccm:read-file")
        changed()
        await until("parked") { self.disk.parkedCount("ccm:read-file") == 1 }
        type(e, "new")
        e.save()
        await until("saved") { !e.isDirty }
        disk.release("ccm:read-file")
        await until("checked") { !e.checking }
        XCTAssertEqual(e.editor.text, "one\ntwo\nnew")
        XCTAssertNil(e.note)
        XCTAssertFalse(e.isDirty)
    }

    func testALostChannelIsNotAMissingFile() async throws {
        let e = try await startEditing()
        type(e, "x")
        disk.cut("ccm:read-file")
        changed()
        await until("noted") { e.note != nil }
        XCTAssertEqual(e.note, .failed("files.edit.err.failed"))
        XCTAssertTrue(e.isDirty)
    }

    func testFilesThatCannotBeEditedAreRefusedWithAReason() async throws {
        func view(_ extra: [String: JSONValue]) -> JSONValue {
            var o: [String: JSONValue] = ["kind": .string("text"), "size": .number(3), "mtimeMs": .number(1), "text": .string("abc")]
            o.merge(extra) { $1 }
            return .object(o)
        }
        let table: [(JSONValue, String)] = [
            (view(["kind": .string("image")]), "files.edit.block.kind"), (view(["kind": .string("binary")]), "files.edit.block.kind"),
            (view(["kind": .string("too-large")]), "files.edit.block.large"), (view(["size": .number(2_097_153)]), "files.edit.block.large"),
            (view(["invalidUtf8": .bool(true)]), "files.edit.block.encoding"),
            (view(["text": .string(String(repeating: "\n", count: 50_000))]), "files.edit.block.lines"),
            (view(["kind": .string("denied")]), "files.edit.err.denied"), (view(["kind": .string("missing")]), "files.edit.err.missing"),
        ]
        await model.open(path)
        for (reply, key) in table {
            disk.force("ccm:read-file", reply)
            await model.startEdit()
            XCTAssertNil(model.edit)
            XCTAssertEqual(model.editBlock, key)
            XCTAssertNotEqual(L.s(key), key)
        }
        disk.cut("ccm:read-file")
        await model.startEdit()
        XCTAssertEqual(model.editBlock, "files.edit.block.unavailable")
    }

    func testAnEditOpenedForAnOldFileIsDropped() async throws {
        await model.open(path)
        disk.hold("ccm:read-file")
        let m = model!
        let start = Task { await m.startEdit() }
        await until("parked") { self.disk.parkedCount("ccm:read-file") == 1 }
        await model.open(dir + "/b.txt")
        disk.release("ccm:read-file")
        await start.value
        XCTAssertNil(model.edit)
        XCTAssertEqual(model.openPath, dir + "/b.txt")
        XCTAssertTrue(model.canEdit)
    }

    func testTheKeyStartsEditingOnlyWhenPlain() async throws {
        await model.open(path)
        XCTAssertFalse(FilesView.editKey("e", [.command], model))
        XCTAssertFalse(FilesView.editKey("x", [], model))
        XCTAssertTrue(FilesView.editKey("e", [], model))
        await until("editing") { self.model.edit != nil }
        XCTAssertFalse(FilesView.editKey("e", [], model))
        let plain = FilesModel(root: dir, source: LocalFileSource())
        await plain.open(path)
        XCTAssertFalse(plain.canEdit)
    }

    func testFindWorksOnTheTextBeingEdited() async throws {
        let e = try await startEditing()
        type(e, "ONE")
        model.query = "one"
        XCTAssertEqual(e.hits.count, 2)
        model.next()
        XCTAssertEqual(e.editor.core.textView.selectedRange(), e.hits[e.hitCursor])
        XCTAssertEqual(model.status, L.f("find.count", e.hitCursor + 1, 2))
        XCTAssertTrue(e.isDirty)
        model.query = "zzz"
        XCTAssertEqual(model.status, L.s("find.none"))
    }

    func testTheFolderIsWatchedAndReleased() async throws {
        try await startEditing()
        await until("watch") { self.disk.count("ccm:watch") == 1 }
        XCTAssertEqual(disk.args("ccm:watch").first, [.string(dir)])
        model.close()
        await until("unwatch") { self.disk.count("ccm:unwatch") == 1 }
    }

    func testAReadOnlyViewFollowsTheDisk() async throws {
        await model.open(path)
        touch("fresh")
        await until("refreshed") { self.model.lines.first?.text == "fresh" }
        XCTAssertEqual(model.viewer, .text)
    }
}
