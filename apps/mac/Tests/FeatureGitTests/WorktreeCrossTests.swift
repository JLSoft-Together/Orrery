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

    func testFileOnlyInTargetCannotBeTaken() async {
        let fake = RemoteFake(Self.reply)
        let m = await ready(fake)
        await m.select(m.files.value!.files[1])
        XCTAssertFalse(m.canTake)
        await m.take()
        XCTAssertTrue(fake.requests("ccm:wt-take").isEmpty)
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
