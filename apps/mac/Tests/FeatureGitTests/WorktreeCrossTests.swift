import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureGit


@MainActor
final class WorktreeCrossTests: XCTestCase {
    private nonisolated static func reply(_ channel: String, _ req: JSONValue) -> JSONValue {
        switch channel {
        case "ccm:wt-diff":
            .object(["ok": .bool(true), "files": .array([
                .object(["path": .string("tài liệu/a b.txt"), "status": .string("M"), "added": .number(1), "removed": .number(1), "binary": .bool(false)]),
                .object(["path": .string("gone.txt"), "status": .string("D"), "added": .number(0), "removed": .number(3), "binary": .bool(false)]),
            ]), "truncated": .bool(false)])
        case "ccm:wt-file-diff": .object(["ok": .bool(true), "text": .string("@@ -1 +1 @@\n-old\n+new\n"), "tooLarge": .bool(false)])
        default: .object(["ok": .bool(true)])
        }
    }

    private func ready(_ fake: RemoteFake) async -> WorktreeCrossModel {
        let m = WorktreeCrossModel(repo: "/r", channels: fake, git: SampleGitSource())
        await m.start()
        return m
    }

    private func first(_ m: WorktreeCrossModel) -> WorktreeFile { m.files.value!.files[0] }

    func testListsDifferencesAndTakesOnce() async {
        let fake = RemoteFake(Self.reply)
        let m = await ready(fake)
        XCTAssertNotNil(m.pair, "\(m.sides)")
        let pair = m.pair!
        await m.select(first(m))
        XCTAssertEqual(m.patch.value?.lines.map(\.tone), [.hunk, .removed, .added, .plain])
        XCTAssertTrue(m.canTake)
        var changed = 0
        m.onChanged = { changed += 1 }
        await m.take()
        XCTAssertEqual(changed, 1)
        let takes = fake.requests("ccm:wt-take")
        XCTAssertEqual(takes.count, 1)
        XCTAssertEqual(takes.first?["dir"]?.string, pair.into.path)
        XCTAssertEqual(takes.first?["from"]?.string, pair.from.branch)
        XCTAssertEqual(takes.first?["path"]?.string, "tài liệu/a b.txt")
        XCTAssertEqual(m.note?.error, false)
    }

    func testUnsavedTextBlocksTake() async {
        let fake = RemoteFake(Self.reply)
        let m = await ready(fake)
        var asked: [String] = []
        m.unsaved = { asked.append($0); return true }
        await m.select(first(m))
        await m.take()
        XCTAssertTrue(fake.requests("ccm:wt-take").isEmpty)
        XCTAssertEqual(asked, [m.pair!.into.path + "/tài liệu/a b.txt"])
        XCTAssertEqual(m.note?.error, true)
    }

    func testFileOnlyInTargetIsDeletedOnceWithoutAnAppConfirm() async {
        let fake = RemoteFake(Self.reply)
        let m = await ready(fake)
        await m.select(m.files.value!.files[1])
        XCTAssertTrue(m.canTake)
        await m.take()
        let takes = fake.requests("ccm:wt-take")
        XCTAssertEqual(takes.count, 1)
        XCTAssertEqual(takes.first?["delete"]?.bool, true)
        XCTAssertEqual(m.note?.text, L.f("m8.wt.deleted", "gone.txt", m.pair!.into.branch))
    }

    private nonisolated static func taken(_ undo: @escaping @Sendable () -> JSONValue) -> RemoteFake.Reply {
        { channel, req in
            switch channel {
            case "ccm:wt-take": .object(["ok": .bool(true), "undo": .string("t1"), "undoDeletes": .bool(true)])
            case "ccm:wt-take-undo": undo()
            default: reply(channel, req)
            }
        }
    }


    func testUndoSurvivesClosingTheComparisonAndTheDialog() async {
        let fake = RemoteFake(Self.taken { .object(["ok": .bool(true)]) })
        let owner = WorktreeModel(channels: fake, git: SampleGitSource())
        owner.setRepo("/r-undo-kept")
        owner.toggleCross()
        await owner.cross!.start()
        let into = owner.cross!.into
        await owner.cross!.select(first(owner.cross!))
        await owner.cross!.take()
        XCTAssertNotNil(owner.cross!.undo)
        owner.toggleCross()
        owner.close()
        let reopened = WorktreeModel(channels: fake, git: SampleGitSource())
        reopened.setRepo("/r-undo-kept")
        reopened.toggleCross()
        await reopened.cross!.start()
        XCTAssertEqual(reopened.cross!.into, into)
        XCTAssertNil(reopened.cross!.undo)
        await reopened.cross!.select(reopened.cross!.files.value!.files[1])
        XCTAssertNil(reopened.cross!.undo)
        await reopened.cross!.select(first(reopened.cross!))
        XCTAssertEqual(reopened.cross!.undo, CrossUndo(token: "t1", deletes: true))
        await reopened.cross!.undoTake()
        XCTAssertNil(reopened.cross!.undo)
    }

    private func refused(_ code: String) -> RemoteFake {
        RemoteFake(Self.taken { .object(["ok": .bool(false), "error": .string(code)]) })
    }

    func testTakeOffersUndoAndUndoSendsTheToken() async {
        let fake = RemoteFake(Self.taken { .object(["ok": .bool(true)]) })
        let m = await ready(fake)
        var changed = 0
        m.onChanged = { changed += 1 }
        await m.select(first(m))
        XCTAssertNil(m.undo)
        await m.take()
        XCTAssertEqual(m.selected, "tài liệu/a b.txt")
        XCTAssertNotNil(m.patch.value)
        XCTAssertEqual(m.undo, CrossUndo(token: "t1", deletes: true))
        await m.undoTake()
        let sent = fake.requests("ccm:wt-take-undo")
        XCTAssertEqual(sent.count, 1)
        XCTAssertEqual(sent.first?["token"]?.string, "t1")
        XCTAssertEqual(sent.first?["dir"]?.string, m.pair!.into.path)
        XCTAssertNil(m.undo)
        XCTAssertEqual(changed, 2)
        XCTAssertEqual(m.note?.text, L.f("m8.wt.undone", "tài liệu/a b.txt"))
    }

    func testUndoErrorsKeepOrDropTheButton() async {
        for (code, key, kept) in [("changed", "m8.wt.undo.err.changed", true), ("failed", "m3.err.failed", true), ("expired", "m8.wt.undo.err.expired", false), ("stale", "m8.wt.undo.err.stale", false), ("skip-worktree", "m8.wt.err.skipWorktree", true)] {
            let m = await ready(refused(code))
            await m.select(first(m))
            await m.take()
            await m.undoTake()
            XCTAssertEqual(m.note?.text, L.s(key), code)
            XCTAssertEqual(m.undo != nil, kept, code)
            XCTAssertFalse(m.taking)
        }
    }

    func testUnsavedTextBlocksUndo() async {
        let fake = RemoteFake(Self.taken { .object(["ok": .bool(true)]) })
        let m = await ready(fake)
        await m.select(first(m))
        await m.take()
        m.unsaved = { _ in true }
        await m.undoTake()
        XCTAssertTrue(fake.requests("ccm:wt-take-undo").isEmpty)
        XCTAssertNotNil(m.undo)
    }

    func testIndexFlagRefusalsHaveTheirOwnText() async {
        for (code, key) in [("skip-worktree", "m8.wt.err.skipWorktree"), ("assume-unchanged", "m8.wt.err.assumeUnchanged")] {
            let fake = RemoteFake { channel, req in
                channel == "ccm:wt-take" ? .object(["ok": .bool(false), "error": .string(code)]) : Self.reply(channel, req)
            }
            let m = await ready(fake)
            await m.select(first(m))
            await m.take()
            XCTAssertEqual(m.note?.text, L.s(key))
            XCTAssertNotEqual(L.s(key), key)
            XCTAssertNil(m.undo)
        }
    }

    func testPickersAreLockedAndALateTakeReplyKeepsOnlyTheUndo() async {
        let fake = RemoteFake(Self.taken { .object(["ok": .bool(true)]) })
        let m = await ready(fake)
        await m.select(first(m))
        fake.hold { channel, _ in channel == "ccm:wt-take" }
        let slow = Task { await m.take() }
        await waitFor { fake.held == 1 }
        let from = m.from
        await m.choose(from: m.into)
        XCTAssertEqual(m.from, from)
        await m.compare()
        fake.release(.object(["ok": .bool(true), "undo": .string("late")]))
        await slow.value
        XCTAssertNil(m.note)
        XCTAssertNil(m.selected)
        await m.select(first(m))
        XCTAssertEqual(m.undo?.token, "late")
    }

    func testChangedDifferenceIsStale() async {
        let fake = RemoteFake(Self.reply)
        let m = await ready(fake)
        await m.select(first(m))
        fake.answerWith { channel, req in
            channel == "ccm:wt-file-diff" ? .object(["ok": .bool(true), "text": .string("+else\n")]) : Self.reply(channel, req)
        }
        await m.take()
        XCTAssertTrue(fake.requests("ccm:wt-take").isEmpty)
        XCTAssertEqual(m.note?.text, L.s("m8.wt.err.stale"))
    }

    func testRefusalsAreShownAndCancelIsSilent() async {
        for (code, key) in [("dirty", "m8.wt.err.dirty"), ("missing", "m8.wt.err.missing"), ("cancelled", "")] {
            let fake = RemoteFake { channel, req in
                channel == "ccm:wt-take" ? .object(["ok": .bool(false), "error": .string(code)]) : Self.reply(channel, req)
            }
            let m = await ready(fake)
            await m.select(first(m))
            await m.take()
            XCTAssertEqual(m.note?.text, key.isEmpty ? nil : L.s(key))
            XCTAssertFalse(m.taking)
        }
    }

    func testLateRepliesAreDropped() async {
        let fake = RemoteFake(Self.reply)
        let m = await ready(fake)
        fake.hold { channel, _ in channel == "ccm:wt-file-diff" }
        let file = first(m)
        let slow = Task { await m.select(file) }
        await waitFor { fake.held == 1 }
        fake.hold { _, _ in false }
        await m.compare()
        fake.release(.object(["ok": .bool(true), "text": .string("+late\n")]))
        await slow.value
        XCTAssertNil(m.selected)
        XCTAssertNil(m.patch.value)
    }

    func testClosingTheDialogDropsTheComparison() async {
        let fake = RemoteFake(Self.reply)
        let owner = WorktreeModel(channels: fake, git: SampleGitSource())
        owner.toggleCross()
        XCTAssertNil(owner.cross)
        owner.setRepo("/r")
        owner.toggleCross()
        XCTAssertNotNil(owner.cross)
        owner.close()
        XCTAssertNil(owner.cross)
    }
}
