import XCTest
import OrreryBridge
@testable import FeatureGit

@MainActor
final class GitLogPictureTests: XCTestCase {
    private final class Blobs: GitRangeReading, @unchecked Sendable {
        let lock = NSLock()
        var asked: [String] = []
        var fail = false

        func ranges(repo: String) async throws -> GitRangeLists? { nil }

        func blob(repo: String, rev: String, path: String, cap: Int) async throws -> Data {
            lock.withLock { asked.append("\(rev):\(path)") }
            if fail { throw CocoaError(.fileReadUnknown) }
            return Data(rev.utf8)
        }

        var requests: [String] { lock.withLock { asked.sorted() } }
    }

    private func file(_ path: String, _ kind: String) -> GitCommitFile {
        try! JSONDecoder().decode(GitCommitFile.self, from: Data(#"{"path":"\#(path)","kind":"\#(kind)"}"#.utf8))
    }

    private func model(_ source: Blobs) -> GitLogModel {
        GitLogModel(repo: "/w", defaults: UserDefaults(suiteName: "gitlog-picture-\(UUID().uuidString)")!, ranges: source)
    }

    private func load(_ m: GitLogModel, _ file: GitCommitFile, token: Int? = nil) async {
        m.loadPicture(root: "/w", hash: "abc", file: file, token: token ?? m.diffToken)
        if token == nil { await waitFor { m.logPicture?.loading == false } }
    }

    func testModifiedImageComparesBothSidesAndAddedOnlyTheNewOne() async {
        let source = Blobs()
        let m = model(source)
        await load(m, file("a.png", "modified"))
        XCTAssertEqual(source.requests, ["abc:a.png", "abc^:a.png"])
        XCTAssertNotNil(m.logPicture?.old)
        XCTAssertNotNil(m.logPicture?.new)
        source.lock.withLock { source.asked = [] }
        await load(m, file("b.png", "added"))
        XCTAssertEqual(source.requests, ["abc:b.png"])
    }

    func testFailedBlobIsShownAndALateReplyIsDropped() async {
        let source = Blobs()
        source.fail = true
        let m = model(source)
        await load(m, file("a.png", "deleted"))
        XCTAssertEqual(m.logPicture?.old, .failed(PictureRules.errorKey(nil)))
        await load(m, file("late.png", "added"), token: m.diffToken - 1)
        await waitFor { source.requests.contains("abc:late.png") }
        for _ in 0..<50 { await Task.yield() }
        XCTAssertEqual(m.logPicture?.loading, true)
    }
}
