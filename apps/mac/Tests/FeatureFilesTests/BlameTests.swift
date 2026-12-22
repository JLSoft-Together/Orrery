import XCTest
import OrreryBridge
@testable import OrreryUI
@testable import FeatureFiles

@MainActor
final class BlameTests: XCTestCase {
    private func reply(_ author: String) -> JSONValue {
        .object([
            "ok": .bool(true), "lines": .array([.string("abc"), .string("abc"), .string("000")]),
            "commits": .object(["abc": .object(["author": .string(author), "time": .number(1_000_000), "summary": .string("init")])]),
        ])
    }

    func testNotesLabelTheFirstLineOfARunAndMarkUncommitted() {
        let notes = BlameParse.notes(reply("Ann"), uncommitted: "U", now: Date(timeIntervalSince1970: 1000))
        XCTAssertEqual(notes.count, 3)
        XCTAssertTrue(notes[0].text.hasPrefix("Ann, "))
        XCTAssertEqual(notes[1].text, "")
        XCTAssertEqual(notes[2].text, "U")
        XCTAssertTrue(notes[1].tip.contains("init"))
    }

    private func wait(_ done: () -> Bool) async {
        for _ in 0..<2000 where !done() { try? await Task.sleep(for: .milliseconds(5)) }
    }

    func testLateReplyForTheOldFileIsDroppedAndErrorsShow() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-bl-\(UUID().uuidString)").resolvingSymlinksInPath().path
        try FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
        addTeardownBlock { try? FileManager.default.removeItem(atPath: dir) }
        for name in ["a.txt", "b.txt"] { try "x\ny\nz\n".write(toFile: dir + "/" + name, atomically: true, encoding: .utf8) }
        let disk = DiskChannels()
        let model = FilesModel(root: dir, source: LocalFileSource(), desk: EditorDesk(hub: ChannelHub(channels: disk)))
        await model.start()
        await model.open(dir + "/a.txt")
        disk.hold("ccm:git-blame")
        disk.force("ccm:git-blame", reply("Old"), reply("New"))
        let first = Task { await model.toggleBlame() }
        await wait { disk.parkedCount("ccm:git-blame") == 1 }
        await model.open(dir + "/b.txt")
        await wait { disk.parkedCount("ccm:git-blame") == 2 }
        disk.release("ccm:git-blame")
        await first.value
        await wait { model.blame?.loading == false }
        XCTAssertEqual(model.blame?.path, dir + "/b.txt")
        XCTAssertTrue(model.blame?.notes.first?.text.hasPrefix("New") == true, "\(String(describing: model.blame))")
        disk.force("ccm:git-blame", .object(["ok": .bool(false), "error": .string("untracked")]))
        await model.loadBlame()
        XCTAssertEqual(model.blame?.error, "files.m2b.blame.err.untracked")
        await model.toggleBlame()
        XCTAssertNil(model.blame)
        model.close()
    }
}
