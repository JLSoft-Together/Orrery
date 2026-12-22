import XCTest
import OrreryBridge
@testable import OrreryUI
@testable import FeatureFiles

@MainActor
final class DraftTests: EditCase {
    let other = "00000000000000aa"

    private func fast(idle: Int = 30, cap: Int = 2000) {
        desk.drafts.timing = DraftTiming(idle: .milliseconds(idle), cap: .milliseconds(cap))
    }

    private func written() -> [[String: JSONValue]] { disk.drafts }

    private func flush(_ id: Double) async -> Bool? {
        let before = disk.count("ccm:editor-save-reply")
        hub.emit(ChannelEvent(name: ChannelEventBridge.editorDraftFlushEvent, payload: .number(id)))
        await until("reply") { self.disk.count("ccm:editor-save-reply") == before + 1 }
        return disk.args("ccm:editor-save-reply").last?[1].bool
    }

    func testADraftIsWrittenOnceAfterTypingStopsWithOwnerAndRisingSeq() async throws {
        fast(idle: 120)
        let e = try await startEditing()
        type(e, "a")
        type(e, "b")
        XCTAssertEqual(disk.count("ccm:draft-write"), 0)
        await until("written") { !self.written().isEmpty }
        XCTAssertEqual(disk.count("ccm:draft-write"), 1)
        let first = try XCTUnwrap(written().first)
        XCTAssertEqual(first["text"]?.string, "one\ntwo\nab")
        XCTAssertEqual(first["root"]?.string, dir)
        XCTAssertEqual(first["baseMtime"]?.number, 1_700_000_000_000)
        XCTAssertEqual(first["owner"]?.string?.count, 16)
        XCTAssertTrue(first["owner"]!.string!.allSatisfy(\.isHexDigit))
        type(e, "c")
        await until("again") { self.written().first?["text"]?.string == "one\ntwo\nabc" }
        XCTAssertEqual(disk.count("ccm:draft-write"), 2)
        XCTAssertGreaterThan(written()[0]["seq"]!.number!, first["seq"]!.number!)
        XCTAssertEqual(written()[0]["owner"], first["owner"])
    }

    func testSteadyTypingStillWritesAtTheCap() async throws {
        fast(idle: 5000, cap: 80)
        let e = try await startEditing()
        for _ in 0..<12 {
            type(e, "a")
            try await Task.sleep(for: .milliseconds(20))
        }
        XCTAssertGreaterThanOrEqual(disk.count("ccm:draft-write"), 1)
    }

    func testSavingDeletesTheDraftAndAFailedSaveKeepsIt() async throws {
        fast()
        let e = try await startEditing()
        type(e, "a")
        await until("written") { !self.written().isEmpty }
        disk.force("ccm:file-write", .object(["ok": .bool(false), "error": .string("denied")]))
        e.save()
        await until("failed") { e.note != nil }
        await settle()
        XCTAssertEqual(written().count, 1)
        XCTAssertEqual(disk.count("ccm:draft-delete"), 0)
        e.note = nil
        e.save()
        await until("deleted") { self.written().isEmpty }
        XCTAssertFalse(e.isDirty)
    }

    func testAStaleRefusalNeverCountsAsKept() async throws {
        let e = try await startEditing()
        type(e, "a")
        disk.force("ccm:draft-write", DiskChannels.no("stale"))
        let ok = await flush(1)
        XCTAssertEqual(ok, false)
        XCTAssertNil(e.draftRefusal)
    }

    func testSecretAndOversizedTextAreRefusedAndSaidSo() async throws {
        fast()
        TempDir.put(dir + "/.env", "A=1", at: 1_700_000_000_000)
        let e = try await startEditing(model, dir + "/.env")
        type(e, "2")
        await until("secret") { e.draftRefusal == .secret }
        let kept = await flush(1)
        XCTAssertEqual(kept, false)
        XCTAssertEqual(disk.count("ccm:draft-write"), 0)
        e.leaveDiscard()
        e.guardLeave(.close)
        e.leaveDiscard()
        await until("closed") { self.model.edit == nil && self.model.viewer == .text }
        await settle()
        let big = try await startEditing(model, path)
        type(big, String(repeating: "y", count: FileEdit.draftMaxBytes))
        await until("large") { big.draftRefusal == .tooLarge }
        XCTAssertEqual(disk.count("ccm:draft-write"), 0)
        let again = await flush(2)
        XCTAssertEqual(again, false)
    }

    func testACoreRefusalShowsTheSameBanner() async throws {
        fast()
        let e = try await startEditing()
        disk.force("ccm:draft-write", DiskChannels.no("secret"))
        type(e, "a")
        await until("refused") { e.draftRefusal == .secret }
        type(e, "b")
        await until("accepted") { e.draftRefusal == nil }
    }

    func testFlushKeepsEveryDirtyFileAndFailsWhenOneCannotBeKept() async throws {
        let second = FilesModel(root: dir, source: LocalFileSource(), desk: desk)
        let a = try await startEditing()
        let b = try await startEditing(second, dir + "/b.txt")
        type(a, "x")
        type(b, "y")
        let ok = await flush(1)
        XCTAssertEqual(ok, true)
        XCTAssertEqual(Set(written().compactMap { $0["text"]?.string }), ["one\ntwo\nx", "beey"])
        XCTAssertNotEqual(written()[0]["owner"], written()[1]["owner"])
        disk.force("ccm:draft-write", DiskChannels.no("failed"))
        type(a, "x")
        type(b, "y")
        let broken = await flush(2)
        XCTAssertEqual(broken, false)
        XCTAssertEqual(disk.count("ccm:draft-write"), 4)
        second.close()
    }

    func testFlushGivesUpBeforeTheCoreStopsWaiting() async throws {
        desk.draftDeadline = .milliseconds(60)
        let e = try await startEditing()
        type(e, "x")
        disk.hold("ccm:draft-write")
        let ok = await flush(1)
        XCTAssertEqual(ok, false)
        disk.release("ccm:draft-write")
    }

    func testOpeningAFileOffersItsDraftAndRestoreKeepsOneDraft() async throws {
        fast()
        disk.seed(path, owner: other, text: "typed before\n", root: dir, baseMtime: 1_700_000_000_000)
        await model.open(path)
        await until("offer") { self.model.offer != nil }
        XCTAssertEqual(model.offer?.row.changed, false)
        await model.restoreOffer()
        let e = try XCTUnwrap(model.edit)
        XCTAssertEqual(e.editor.text, "typed before\n")
        XCTAssertTrue(e.isDirty)
        XCTAssertNil(model.offer)
        XCTAssertNil(e.note)
        await until("replaced") { self.written().count == 1 && self.written()[0]["owner"]?.string != self.other }
        XCTAssertEqual(written()[0]["text"]?.string, "typed before\n")
    }

    func testRestoringOverAChangedFileEndsInConflict() async throws {
        disk.seed(path, owner: other, text: "old work\n", root: dir, baseMtime: 1_600_000_000_000)
        await model.open(path)
        await until("offer") { self.model.offer != nil }
        XCTAssertEqual(model.offer?.row.changed, true)
        await model.restoreOffer()
        let e = try XCTUnwrap(model.edit)
        await until("checked") { !e.checking }
        XCTAssertTrue(e.isConflict)
        XCTAssertFalse(e.canSave)
        XCTAssertEqual(e.editor.text, "old work\n")
        XCTAssertEqual(TempDir.text(path), "one\ntwo\n")
    }

    func testDiscardingAnOfferTakesASecondClick() async throws {
        disk.seed(path, owner: other, text: "old", root: dir, baseMtime: 1)
        await model.open(path)
        await until("offer") { self.model.offer != nil }
        model.discardOffer()
        await settle()
        XCTAssertEqual(disk.count("ccm:draft-delete"), 0)
        XCTAssertEqual(model.offer?.confirm, true)
        model.discardOffer()
        await until("gone") { self.written().isEmpty }
        await settle()
        XCTAssertNil(model.offer)
    }

    func testAnUnreadableDraftSaysSoAndALateListIsDropped() async throws {
        disk.seed(path, owner: other, text: "old", root: dir, baseMtime: 1)
        await model.open(path)
        await until("offer") { self.model.offer != nil }
        disk.force("ccm:draft-read", DiskChannels.no("missing"))
        await model.restoreOffer()
        XCTAssertEqual(model.offer?.failed, true)
        XCTAssertNil(model.edit)
        disk.hold("ccm:draft-list")
        await model.open(dir + "/b.txt")
        await model.open(path)
        await model.open(dir + "/b.txt")
        disk.release("ccm:draft-list")
        await settle()
        XCTAssertNil(model.offer)
    }

    func testTwoEditorsOfOneFileNeverDeleteEachOthersDraft() async throws {
        fast()
        let second = FilesModel(root: dir, source: LocalFileSource(), desk: desk)
        let a = try await startEditing()
        let b = try await startEditing(second, path)
        type(a, "a")
        type(b, "b")
        await until("both") { self.written().count == 2 }
        await second.open(path)
        await settle()
        XCTAssertNil(second.offer)
        b.guardLeave(.close)
        b.leaveDiscard()
        await until("one left") { self.written().count == 1 }
        XCTAssertEqual(written()[0]["owner"]?.string, a.draft.owner)
        second.close()
    }

    func testCompareShowsBothSidesAndTimesOut() async throws {
        disk.seed(path, owner: other, text: "one\nTWO\n", root: dir, baseMtime: 1)
        await model.open(path)
        await until("offer") { self.model.offer != nil }
        model.toggleCompare()
        XCTAssertEqual(model.offer?.compare, .loading)
        await until("ready") { self.model.offer?.compare != .loading }
        guard case .ready(let diff) = model.offer?.compare else { return XCTFail("no diff") }
        XCTAssertEqual(diff.lines.filter { $0.kind == .added }.map(\.text), ["TWO"])
        XCTAssertEqual(diff.lines.filter { $0.kind == .removed }.map(\.text), ["two"])
        model.toggleCompare()
        XCTAssertNil(model.offer?.compare)
        model.compareDeadline = .milliseconds(30)
        disk.hold("ccm:draft-read")
        model.toggleCompare()
        await until("timeout") { self.model.offer?.compare == .failed }
        disk.release("ccm:draft-read")
        await settle()
        XCTAssertEqual(model.offer?.compare, .failed)
    }

    func testStartupNoticeCountsDraftsAndTheListDiscardsAndCopies() async throws {
        disk.seed(path, owner: other, text: "one", root: dir, baseMtime: 1)
        disk.seed(dir + "/b.txt", owner: "00000000000000bb", text: "two", root: dir, baseMtime: 1)
        let center = desk.drafts
        center.startupDelay = .milliseconds(5)
        disk.force("ccm:draft-list", DiskChannels.no("denied"))
        await center.checkStartup()
        XCTAssertEqual(center.found, 2)
        var copied: [String] = []
        center.copy = { copied.append($0) }
        center.openList()
        XCTAssertEqual(center.found, 0)
        await until("loaded") { center.phase == .ready }
        let row = try XCTUnwrap(center.rows.first { $0.path == self.path })
        await center.copyText(row)
        XCTAssertEqual(copied, ["one"])
        center.discard(row)
        XCTAssertEqual(center.rows.count, 2)
        center.discard(row)
        XCTAssertEqual(center.rows.count, 1)
        await until("deleted") { self.written().count == 1 }
        disk.force("ccm:draft-list", DiskChannels.no("failed"))
        await center.load()
        XCTAssertEqual(center.phase, .failed)
    }
}
