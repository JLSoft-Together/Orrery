import XCTest
@testable import OrreryBridge
@testable import FeatureGit

final class GitRangeTests: XCTestCase {
    private var dir = URL(fileURLWithPath: "/")

    override func setUpWithError() throws {
        dir = FileManager.default.temporaryDirectory.appendingPathComponent("m12-range-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: dir)
    }

    private func git(_ args: [String]) throws {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "/usr/bin/git")
        p.arguments = ["-C", dir.path, "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"] + args
        p.environment = ["GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "HOME": dir.path]
        p.standardOutput = FileHandle.nullDevice
        p.standardError = FileHandle.nullDevice
        try p.run()
        p.waitUntilExit()
        XCTAssertEqual(p.terminationStatus, 0, args.joined(separator: " "))
    }

    private func commit(_ name: String) throws {
        try Data(name.utf8).write(to: dir.appendingPathComponent(name))
        try git(["add", "."])
        try git(["commit", "-qm", name])
    }

    func testIncomingOutgoingAndNoUpstream() async throws {
        try git(["init", "-q", "-b", "main"])
        try commit("base")
        let source = ProcessGitSource()
        let none = try await source.ranges(repo: dir.path)
        XCTAssertNil(none)
        try git(["checkout", "-q", "-b", "work"])
        try git(["branch", "-q", "--set-upstream-to=main"])
        try commit("mine")
        try git(["checkout", "-q", "main"])
        try commit("theirs")
        try git(["checkout", "-q", "work"])
        let lists = try await source.ranges(repo: dir.path)
        XCTAssertEqual(lists?.upstream, "main")
        XCTAssertEqual(lists?.incoming.map(\.subject), ["theirs"])
        XCTAssertEqual(lists?.outgoing.map(\.subject), ["mine"])
        let hash = lists?.outgoing.first?.hash ?? ""
        let data = try await source.blob(repo: dir.path, rev: hash, path: "mine", cap: 100)
        XCTAssertEqual(String(decoding: data, as: UTF8.self), "mine")
        do {
            _ = try await source.blob(repo: dir.path, rev: "--x", path: "mine", cap: 10)
            XCTFail("revision")
        } catch {}
    }
}

@MainActor
final class GitRangeModelTests: XCTestCase {
    private final class Held: GitRangeReading, @unchecked Sendable {
        let gate = AsyncStream<GitRangeLists>.makeStream()

        func ranges(repo: String) async throws -> GitRangeLists? {
            for await v in gate.stream { return v }
            return nil
        }

        func blob(repo: String, rev: String, path: String, cap: Int) async throws -> Data { Data() }
    }

    func testLateReplyAfterCloseIsDropped() async {
        let source = Held()
        let m = GitRangeModel(source: source)
        let task = Task { await m.show(root: "/r") }
        await waitFor { m.phase == .loading }
        m.close()
        source.gate.continuation.yield(GitRangeLists(upstream: "x", incoming: [], outgoing: []))
        await task.value
        XCTAssertEqual(m.phase, .idle)
        XCTAssertFalse(m.open)
    }
}
