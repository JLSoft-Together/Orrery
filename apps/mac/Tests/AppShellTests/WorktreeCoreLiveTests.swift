import XCTest
import Synchronization
@testable import OrreryBridge
@preconcurrency import OrreryFFI
@testable import AppShell
@testable import FeatureGit

@MainActor
final class WorktreeCoreLiveTests: XCTestCase {
    private let git = "/usr/bin/git"

    @discardableResult
    private func sh(_ dir: String, _ args: [String]) throws -> String {
        let base = ["-C", dir, "-c", "user.email=t@t", "-c", "user.name=t", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"]
        let old = "2020-01-01T00:00:00Z"
        let out = try ProcessGitSource.execute("/usr/bin/env", ["GIT_AUTHOR_DATE=" + old, "GIT_COMMITTER_DATE=" + old, git] + base + args, timeout: 20, cap: 1 << 16)
        return String(decoding: out.1, as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private func put(_ path: String, _ text: String) throws {
        try text.write(toFile: path, atomically: true, encoding: .utf8)
    }

    func testCreateMergeAndRemoveAgainstTheRealCoreInATemporaryRepo() async throws {
        try XCTSkipUnless(FileManager.default.isExecutableFile(atPath: git))
        let base = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-mac-wt-\(UUID().uuidString.prefix(8))")
        try FileManager.default.createDirectory(at: base.appendingPathComponent("data/claude/projects"), withIntermediateDirectories: true)
        let root = base.resolvingSymlinksInPath().path
        let dir = root + "/repo"
        try FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
        setenv("GIT_CONFIG_GLOBAL", "/dev/null", 1)
        setenv("GIT_CONFIG_NOSYSTEM", "1", 1)
        defer {
            for name in ["GIT_CONFIG_GLOBAL", "GIT_CONFIG_NOSYSTEM"] { unsetenv(name) }
            try? FileManager.default.removeItem(at: base)
        }
        try sh(dir, ["init", "-q", "-b", "main"])
        for (k, v) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false"), ("core.hooksPath", "/dev/null")] {
            try sh(dir, ["config", k, v])
        }
        try put(dir + "/a.txt", "one\n")
        try sh(dir, ["add", "a.txt"])
        try sh(dir, ["commit", "-q", "-m", "init"])

        CoreEnv.apply([
            "CCM_DATA_DIR": root + "/data", "CCM_PORT": String(Int.random(in: 47100...47900)), "CLAUDE_CONFIG_DIR": root + "/data/claude",
            "CCM_CODEX": "0", "CCM_VERIFY_PROCESSES": "0",
        ])
        let asked = Mutex<[String]>([])
        let answer = Mutex(true)
        var hooks = MacUiHooks(show: {}, settings: {}, quit: {})
        hooks.badge = { _, _ in }
        hooks.attention = { _ in }
        hooks.confirm = { req in
            asked.withLock { $0.append(req.title + " " + req.detail) }
            return answer.withLock { $0 } ? 0 : req.cancel
        }
        let host = try await CoreHost.prepare(version: "9.9.9", args: [])
        defer { host.shutdown() }
        host.attach(ui: MacUi(hooks: hooks), fx: MacEffects(hooks: hooks))
        try host.boot()
        let slot = CoreSlot()
        await slot.set(host)
        let model = WorktreeModel(channels: FfiChannels(slot: slot), git: ProcessGitSource())
        model.setRepo(dir)
        await model.show()
        XCTAssertEqual(model.rows, .ready([]))

        for name in ["feat/ff", "feat/squash", "feat/dirty"] {
            model.branchName = name
            await model.create()
            XCTAssertEqual(model.note?.error, false, model.note?.text ?? "")
        }
        func row(_ name: String) throws -> WorktreeRow { try XCTUnwrap(model.list.first { $0.branch == name }, "\(model.rows)") }
        for name in ["ff", "squash"] {
            let path = try row("feat/" + name).path
            try put(path + "/\(name).txt", "x\n")
            try sh(path, ["add", "."])
            try sh(path, ["commit", "-q", "-m", name])
        }
        try put(try row("feat/dirty").path + "/loose.txt", "keep me\n")
        await model.scan(ask: true)
        XCTAssertFalse(try row("feat/ff").reasons.contains("recent"))
        XCTAssertTrue(model.canMerge(try row("feat/ff")))
        XCTAssertFalse(model.canRemove(try row("feat/ff")))
        XCTAssertTrue(model.blockers(try row("feat/ff")).contains("notMerged"))
        XCTAssertFalse(model.canRemove(try row("feat/dirty")))
        XCTAssertTrue(model.blockers(try row("feat/dirty")).contains("dirty"))

        await model.toggleFiles(try row("feat/ff"))
        XCTAssertEqual(model.files.value?.files.map(\.path), ["ff.txt"], "\(model.files)")

        answer.withLock { $0 = false }
        let before = try sh(dir, ["rev-parse", "HEAD"])
        await model.merge(try row("feat/ff"), mode: .ff)
        XCTAssertEqual(asked.withLock { $0.count }, 1)
        XCTAssertEqual(try sh(dir, ["rev-parse", "HEAD"]), before)
        answer.withLock { $0 = true }
        asked.withLock { $0 = [] }
        await model.merge(try row("feat/ff"), mode: .ff)
        XCTAssertEqual(asked.withLock { $0.count }, 1)
        XCTAssertTrue(asked.withLock { $0.first.map { $0.contains("feat/ff") && $0.contains("main") } == true })
        XCTAssertEqual(try sh(dir, ["log", "-1", "--format=%s"]), "ff")

        asked.withLock { $0 = [] }
        await model.merge(try row("feat/squash"), mode: .squash)
        XCTAssertEqual(asked.withLock { $0.count }, 1)
        XCTAssertEqual(try sh(dir, ["log", "-1", "--format=%s"]), "Squash feat/squash", model.note?.text ?? "")

        let ff = try row("feat/ff")
        model.sessions = { [WorktreeSession(id: "t", cwd: ff.path, title: "agent", status: .working)] }
        XCTAssertFalse(model.canRemove(ff))
        model.sessions = { [] }
        await model.scan(ask: true)
        asked.withLock { $0 = [] }
        answer.withLock { $0 = false }
        await model.remove(try row("feat/ff"))
        XCTAssertEqual(asked.withLock { $0.count }, 1, model.note?.text ?? "")
        XCTAssertTrue(FileManager.default.fileExists(atPath: ff.path))
        answer.withLock { $0 = true }
        asked.withLock { $0 = [] }
        await model.remove(try row("feat/ff"))
        XCTAssertEqual(asked.withLock { $0.count }, 1)
        XCTAssertTrue(asked.withLock { $0.first?.contains("feat/ff") == true })
        XCTAssertFalse(FileManager.default.fileExists(atPath: ff.path), model.note?.text ?? "")
        XCTAssertEqual(try sh(dir, ["branch", "--list", "feat/ff"]), "")
        XCTAssertTrue(FileManager.default.fileExists(atPath: try row("feat/dirty").path + "/loose.txt"))
    }
}
