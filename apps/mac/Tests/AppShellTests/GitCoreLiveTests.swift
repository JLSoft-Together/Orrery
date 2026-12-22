import XCTest
import Synchronization
@testable import OrreryBridge
@preconcurrency import OrreryFFI
@testable import AppShell
@testable import FeatureFiles
@testable import FeatureGit
@testable import OrreryUI

@MainActor
final class GitCoreLiveTests: XCTestCase {
    private let git = "/usr/bin/git"

    @discardableResult
    private func sh(_ dir: String, _ args: [String]) throws -> String {
        let base = ["-C", dir, "-c", "user.email=t@t", "-c", "user.name=t", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"]
        let out = try ProcessGitSource.execute(git, base + args, timeout: 20, cap: 1 << 16)
        return String(decoding: out.1, as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private func put(_ path: String, _ text: String) throws {
        try text.write(toFile: path, atomically: true, encoding: .utf8)
    }

    private func text(_ path: String) -> String? { try? String(contentsOfFile: path, encoding: .utf8) }

    func testPushAmendStashHistoryAndDraftsAgainstTheRealCoreInATemporaryRepo() async throws {
        try XCTSkipUnless(FileManager.default.isExecutableFile(atPath: git))
        let base = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-mac-git-\(UUID().uuidString.prefix(8))")
        try FileManager.default.createDirectory(at: base.appendingPathComponent("data/claude/projects"), withIntermediateDirectories: true)
        let root = base.resolvingSymlinksInPath().path
        let dir = root + "/repo"
        let remote = root + "/remote.git"
        try FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
        setenv("GIT_CONFIG_GLOBAL", "/dev/null", 1)
        setenv("GIT_CONFIG_NOSYSTEM", "1", 1)
        defer {
            unsetenv("GIT_CONFIG_GLOBAL")
            unsetenv("GIT_CONFIG_NOSYSTEM")
            try? FileManager.default.removeItem(at: base)
        }
        _ = try ProcessGitSource.execute(git, ["init", "-q", "--bare", "-b", "main", remote], timeout: 20, cap: 1 << 12)
        try sh(dir, ["init", "-q", "-b", "main"])
        for (k, v) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false"), ("core.hooksPath", "/dev/null")] {
            try sh(dir, ["config", k, v])
        }
        try put(dir + "/a.txt", "one\n")
        try sh(dir, ["add", "a.txt"])
        try sh(dir, ["commit", "-q", "-m", "init"])
        try sh(dir, ["remote", "add", "origin", remote])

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
            asked.withLock { $0.append(req.title) }
            return answer.withLock { $0 } ? 0 : req.cancel
        }
        let host = try await CoreHost.prepare(version: "9.9.9", args: [])
        defer { host.shutdown() }
        host.attach(ui: MacUi(hooks: hooks), fx: MacEffects(hooks: hooks))
        try host.boot()
        let slot = CoreSlot()
        await slot.set(host)
        let channels = FfiChannels(slot: slot)
        let hub = ChannelHub(channels: channels)
        let defaults = UserDefaults(suiteName: "git-live-\(UUID().uuidString)")!

        let push = GitPushModel(core: CoreRepo(channels: channels, cwd: dir))
        await push.open(root: dir, reference: "refs/heads/main")
        XCTAssertEqual(push.form?.current?.hasUpstream, false, "\(String(describing: push.form?.previewError))")
        XCTAssertEqual(push.form?.setUpstream, true)
        XCTAssertEqual(push.form?.current?.commits.map(\.subject), ["init"])
        await push.submit()
        XCTAssertNil(push.form, "\(String(describing: push.form?.failure))")
        XCTAssertEqual(try sh(remote, ["rev-parse", "main"]), try sh(dir, ["rev-parse", "HEAD"]))
        XCTAssertEqual(try sh(dir, ["rev-parse", "--abbrev-ref", "main@{upstream}"]), "origin/main")

        let other = root + "/other"
        _ = try ProcessGitSource.execute(git, ["clone", "-q", remote, other], timeout: 20, cap: 1 << 12)
        try put(other + "/b.txt", "theirs\n")
        try sh(other, ["add", "b.txt"])
        try sh(other, ["commit", "-q", "-m", "theirs"])
        try sh(other, ["push", "-q", "origin", "main"])
        let theirs = try sh(remote, ["rev-parse", "main"])
        try put(dir + "/c.txt", "mine\n")
        try sh(dir, ["add", "c.txt"])
        try sh(dir, ["commit", "-q", "-m", "mine"])
        await push.open(root: dir, reference: "refs/heads/main")
        await push.submit()
        XCTAssertEqual(push.form?.failure?.code, "non-ff")
        XCTAssertEqual(try sh(remote, ["rev-parse", "main"]), theirs)
        push.close()

        let changes = ChangesModel(repo: dir, git: ProcessGitSource(), defaults: defaults, channels: channels)
        await changes.load()
        XCTAssertTrue(changes.canAmend)
        await changes.setAmend(true)
        changes.commitMessage = "mine reworded"
        answer.withLock { $0 = false }
        asked.withLock { $0 = [] }
        await changes.commit()
        XCTAssertEqual(asked.withLock { $0.count }, 1)
        XCTAssertEqual(try sh(dir, ["log", "-1", "--format=%s"]), "mine")
        answer.withLock { $0 = true }
        asked.withLock { $0 = [] }
        await changes.setAmend(true)
        await changes.commit()
        XCTAssertEqual(asked.withLock { $0.count }, 1)
        XCTAssertEqual(try sh(dir, ["log", "-1", "--format=%s"]), "mine reworded", changes.note?.text ?? "")

        try put(dir + "/a.txt", "stashed\n")
        try sh(dir, ["stash", "push", "-q", "-m", "wip"])
        try put(dir + "/a.txt", "committed\n")
        try sh(dir, ["commit", "-qam", "diverge"])
        await changes.load()
        await changes.openStashes()
        let entry = try XCTUnwrap(changes.stashes?.items.first)
        XCTAssertEqual(entry.message, "wip")
        changes.unsaved = { _ in true }
        await changes.runStash(.pop, entry)
        XCTAssertEqual(text(dir + "/a.txt"), "committed\n")
        changes.unsaved = nil
        await changes.runStash(.pop, entry)
        XCTAssertEqual(changes.stashes?.note?.text, L.s("git.m2.stash.error.conflict"))
        XCTAssertEqual(changes.stashes?.items.map(\.hash), [entry.hash])
        XCTAssertEqual(changes.files.first { $0.path == "a.txt" }?.kind, .conflicted)
        await changes.markResolved("a.txt")
        XCTAssertEqual(changes.files.first { $0.path == "a.txt" }?.kind, .conflicted)
        try put(dir + "/a.txt", "resolved\n")
        await changes.markResolved("a.txt")
        XCTAssertNotEqual(changes.files.first { $0.path == "a.txt" }?.kind, .conflicted)
        answer.withLock { $0 = false }
        asked.withLock { $0 = [] }
        await changes.runStash(.drop, entry)
        XCTAssertEqual(asked.withLock { $0.count }, 1)
        XCTAssertEqual(changes.stashes?.items.count, 1)
        answer.withLock { $0 = true }
        await changes.runStash(.drop, entry)
        XCTAssertEqual(changes.stashes?.items.count, 0)

        let file = dir + "/a.txt"
        let desk = EditorDesk(hub: hub)
        let files = FilesModel(root: dir, source: LocalFileSource(), desk: desk)
        await files.start()
        await files.open(file)
        guard case .success(let registered) = await hub.call("ccm:log-refs", [.string(dir)]), registered["ok"]?.bool == true else { return XCTFail("repo not registered") }
        let before = try XCTUnwrap(text(file))
        let mtime = try await mtimeMs(hub, file)
        let saved = await hub.call("ccm:file-write", [.object(["path": .string(file), "text": .string("second\n"), "expectedMtime": .number(mtime)])])
        XCTAssertEqual(try saved.get()["ok"]?.bool, true, "\(saved)")
        await files.openHistory()
        XCTAssertEqual(files.history?.versions.count, 1, files.history?.error ?? "")
        XCTAssertEqual(files.history?.restorable, true)
        files.askRestore()
        try put(file, "changed outside\n")
        try FileManager.default.setAttributes([.modificationDate: Date().addingTimeInterval(60)], ofItemAtPath: file)
        await files.confirmRestore()
        XCTAssertEqual(text(file), "changed outside\n")
        XCTAssertEqual(files.history?.note, "files.m2.history.restore.changed")
        files.askRestore()
        await files.confirmRestore()
        XCTAssertEqual(text(file), before)
        XCTAssertEqual(files.history?.note, "files.m2.history.restore.done")

        func row(_ reply: Result<JSONValue, ChannelError>) throws -> [JSONValue] { try reply.get()["drafts"]?.array ?? [] }
        let owner = "00000000000000aa"
        let write = await hub.call("ccm:draft-write", [.object([
            "path": .string(file), "root": .string(dir), "owner": .string(owner), "text": .string("draft text"), "seq": .number(1),
            "base": .number(try await mtimeMs(hub, file)),
        ])])
        XCTAssertEqual(try write.get()["ok"]?.bool, true, "\(write)")
        let listed = await hub.call("ccm:draft-list", [.object(["live": .array([])])])
        XCTAssertEqual(try row(listed).compactMap { $0["owner"]?.string }, [owner], "\(listed)")
        let read = await hub.call("ccm:draft-read", [.object(["path": .string(file), "owner": .string(owner)])])
        XCTAssertEqual(try read.get()["text"]?.string, "draft text", "\(read)")
        let deleted = await hub.call("ccm:draft-delete", [.object(["path": .string(file), "owner": .string(owner), "seq": .number(2)])])
        XCTAssertEqual(try deleted.get()["ok"]?.bool, true)
        let after = await hub.call("ccm:draft-list", [.object(["live": .array([])])])
        XCTAssertEqual(try row(after).count, 0, "\(after)")
        files.close()
    }

    private func mtimeMs(_ hub: ChannelHub, _ path: String) async throws -> Double {
        let reply = await hub.call("ccm:read-file", [.string(path)])
        return try XCTUnwrap(EditorDiskView.parse(try reply.get())).mtimeMs
    }
}
