import XCTest
import OrreryBridge
@testable import OrreryUI
@testable import FeatureFiles

@MainActor
final class EntryTests: EditCase {
    private func create(_ name: String, directory: Bool = false, parent: String? = nil) async {
        model.startNew(directory: directory, parent: parent)
        model.typeEntry(name)
        await model.commitEntry()
    }

    func testCreatingAFileOpensItAndAFolderShowsInTheTree() async {
        await model.start()
        await create("sub", directory: true)
        XCTAssertNil(model.entry.op)
        XCTAssertTrue(model.rows.contains { $0.entry.name == "sub" })
        XCTAssertNil(model.openPath)
        await create("new.txt")
        XCTAssertEqual(model.openPath, dir + "/sub/new.txt")
        XCTAssertTrue(model.rows.contains { $0.entry.name == "new.txt" && $0.depth == 1 })
        XCTAssertEqual(disk.args("ccm:create-entry").last?[0]["kind"]?.string, "file")
        XCTAssertEqual(disk.args("ccm:create-entry").first?[0]["kind"]?.string, "directory")
    }

    func testEveryCoreErrorKeepsTheFormWithItsOwnText() async {
        await model.start()
        let cases: [(JSONValue, String)] = [
            (DiskChannels.no("exists"), "files.entry.err.exists"), (DiskChannels.no("denied"), "files.entry.err.denied"),
            (DiskChannels.no("missing"), "files.entry.err.missing"), (DiskChannels.no("busy"), "files.entry.err.busy"),
            (DiskChannels.no("failed"), "files.entry.err.failed"), (DiskChannels.no("invalid", "dot"), "files.entry.bad.dot"),
            (DiskChannels.no("invalid", "zzz"), "files.entry.err.failed"),
        ]
        for (reply, key) in cases {
            for channel in ["ccm:create-entry", "ccm:rename-entry", "ccm:trash-entry"] {
                disk.force(channel, reply)
                switch channel {
                case "ccm:create-entry": await create("x")
                case "ccm:rename-entry":
                    model.startRename(path, directory: false)
                    await model.commitEntry()
                default:
                    model.startTrash(path, directory: false)
                    await model.confirmTrash()
                }
                XCTAssertEqual(model.entry.error, key)
                XCTAssertNotEqual(L.s(key), key)
                XCTAssertFalse(model.entry.busy)
                model.cancelEntry()
            }
        }
        disk.cut("ccm:create-entry")
        await create("x")
        XCTAssertEqual(model.entry.error, "files.entry.err.failed")
    }

    func testRenamingTheOpenFileMovesThePaneAndOtherPanes() async throws {
        await model.start()
        let second = FilesModel(root: dir, source: LocalFileSource(), desk: desk)
        await second.open(path)
        try await startEditing()
        model.startRename(path, directory: false)
        XCTAssertEqual(model.entry.name, "a.txt")
        model.typeEntry("z.txt")
        await model.commitEntry()
        XCTAssertEqual(model.openPath, dir + "/z.txt")
        XCTAssertNil(model.edit)
        XCTAssertEqual(second.openPath, dir + "/z.txt")
        XCTAssertTrue(model.rows.contains { $0.entry.name == "z.txt" })
        XCTAssertFalse(model.rows.contains { $0.entry.name == "a.txt" })
        second.close()
    }

    func testTrashingTheOpenFileClosesItAfterOneConfirm() async {
        await model.start()
        await model.open(path)
        model.startTrash(path, directory: false)
        XCTAssertEqual(disk.count("ccm:trash-entry"), 0)
        XCTAssertEqual(model.entry.trash?.name, "a.txt")
        await model.confirmTrash()
        XCTAssertEqual(disk.count("ccm:trash-entry"), 1)
        XCTAssertNil(model.entry.trash)
        XCTAssertNil(model.openPath)
        XCTAssertEqual(model.viewer, .none)
        XCTAssertFalse(model.rows.contains { $0.entry.name == "a.txt" })
    }

    func testUnsavedWorkInAnotherPaneBlocksRenameAndTrashAtBothSteps() async throws {
        await model.start()
        let second = FilesModel(root: dir, source: LocalFileSource(), desk: desk)
        model.startTrash(path, directory: false)
        let e = try await startEditing(second, path)
        type(e, "x")
        await model.confirmTrash()
        XCTAssertEqual(model.entry.error, "files.entry.dirty")
        model.startTrash(dir, directory: true)
        XCTAssertNil(model.entry.trash?.path == dir ? model.entry.trash : nil)
        model.startRename(path, directory: false)
        XCTAssertEqual(model.entry.error, "files.entry.dirty")
        model.typeEntry("q.txt")
        await model.commitEntry()
        XCTAssertEqual(model.entry.error, "files.entry.dirty")
        model.startTrash(path, directory: false)
        XCTAssertTrue(model.entry.locked)
        await model.confirmTrash()
        XCTAssertEqual(disk.count("ccm:trash-entry") + disk.count("ccm:rename-entry"), 0)
        second.close()
    }

    func testALateReplyDoesNotTouchANewerForm() async {
        await model.start()
        disk.hold("ccm:create-entry")
        disk.force("ccm:create-entry", DiskChannels.no("busy"))
        model.startNew(directory: false)
        model.typeEntry("x")
        let first = Task { await model.commitEntry() }
        await until("sent") { self.disk.parkedCount("ccm:create-entry") == 1 }
        model.cancelEntry()
        model.startNew(directory: true)
        disk.release("ccm:create-entry")
        await first.value
        XCTAssertNil(model.entry.error)
        XCTAssertEqual(model.entry.op, .new(parent: dir, directory: true))
        XCTAssertFalse(model.entry.busy)
    }

    func testAllowingAFolderRetriesTheEditAndARefusalSticks() async throws {
        await model.open(path)
        let denied = JSONValue.object(["kind": .string("denied")])
        disk.force("ccm:read-file", denied)
        await model.startEdit()
        XCTAssertTrue(model.editDenied)
        disk.force("ccm:request-access", .bool(false))
        await model.allowEdit()
        XCTAssertEqual(model.access, .refused)
        XCTAssertNil(model.edit)
        await model.allowEdit()
        XCTAssertNotNil(model.edit)
        XCTAssertNil(model.editBlock)
        XCTAssertEqual(disk.args("ccm:request-access").last, [.string(path)])
    }

    func testAllowingAfterADeniedSaveReadsTheFileAgain() async throws {
        let e = try await startEditing()
        type(e, "x")
        disk.force("ccm:file-write", .object(["ok": .bool(false), "error": .string("denied")]))
        e.save()
        await until("failed") { e.note != nil }
        let reads = disk.count("ccm:read-file")
        await model.allowSave()
        await until("read again") { self.disk.count("ccm:read-file") > reads && !e.checking }
        XCTAssertNil(e.note)
        XCTAssertTrue(e.isDirty)
    }

    func testALateAccessAnswerAfterSwitchingFilesIsDropped() async {
        await model.open(path)
        disk.force("ccm:read-file", .object(["kind": .string("denied")]))
        await model.startEdit()
        disk.hold("ccm:request-access")
        let ask = Task { await model.allowEdit() }
        await until("asking") { self.disk.parkedCount("ccm:request-access") == 1 }
        await model.open(dir + "/b.txt")
        disk.release("ccm:request-access")
        await ask.value
        XCTAssertNil(model.edit)
    }

    func testAllowingAnEntryAsksForItsFolder() async {
        await model.start()
        disk.force("ccm:create-entry", DiskChannels.no("denied"))
        await create("x")
        XCTAssertTrue(model.entry.denied)
        await model.allowEntry()
        XCTAssertNil(model.entry.error)
        XCTAssertEqual(disk.args("ccm:request-access"), [[.string(dir)]])
    }

    func testTreeKeysFollowTheSharedRules() async {
        await model.open(path)
        XCTAssertFalse(FilesView.treeKey("\u{7F}", [], model))
        XCTAssertTrue(FilesView.treeKey("\u{7F}", .command, model))
        XCTAssertNotNil(model.entry.trash)
        XCTAssertFalse(FilesView.treeKey("\u{F709}", .shift, model))
        model.cancelEntry()
        XCTAssertTrue(FilesView.treeKey("\u{F709}", .shift, model))
        XCTAssertEqual(model.entry.op, .rename(path: path, directory: false))
    }
}
