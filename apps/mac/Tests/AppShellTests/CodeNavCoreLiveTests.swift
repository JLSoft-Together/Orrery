import XCTest
import Synchronization
import AppShell
@testable import OrreryBridge
import OrreryUI
@testable import FeatureGit
import FeatureFiles

@MainActor
final class CodeNavCoreLiveTests: XCTestCase {
    private let git = "/usr/bin/git"

    @discardableResult
    private func sh(_ dir: String, _ args: [String]) throws -> String {
        let base = ["-C", dir, "-c", "user.email=t@t", "-c", "user.name=t", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"]
        let out = try ProcessGitSource.execute("/usr/bin/env", [git] + base + args, timeout: 20, cap: 1 << 16)
        return String(decoding: out.1, as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private func put(_ path: String, _ text: String) throws {
        try text.write(toFile: path, atomically: true, encoding: .utf8)
    }

    private func read(_ path: String) throws -> String { try String(contentsOfFile: path, encoding: .utf8) }

    func testSearchAndTakeAgainstTheRealCoreInATemporaryRepo() async throws {
        try XCTSkipUnless(FileManager.default.isExecutableFile(atPath: git))
        let base = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-mac-nav-\(UUID().uuidString.prefix(8))")
        try FileManager.default.createDirectory(at: base.appendingPathComponent("data/claude/projects"), withIntermediateDirectories: true)
        let root = base.resolvingSymlinksInPath().path
        let dir = root + "/repo"
        let other = root + "/repo-khác"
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
        let file = "ghi chú.rs"
        try put(dir + "/" + file, "pub fn load() {}\n// TODO: one\nfn main() { load(); }\n")
        try sh(dir, ["add", "."])
        try sh(dir, ["commit", "-q", "-m", "init"])
        try sh(dir, ["worktree", "add", "-q", "-b", "feat/x", other])
        try put(other + "/" + file, "pub fn load() {}\n// từ nhánh x\n")
        try sh(other, ["commit", "-q", "-am", "x"])

        CoreEnv.apply([
            "CCM_DATA_DIR": root + "/data", "CCM_PORT": String(Int.random(in: 47100...47900)), "CLAUDE_CONFIG_DIR": root + "/data/claude",
            "CCM_CODEX": "0", "CCM_VERIFY_PROCESSES": "0",
        ])
        let asked = Mutex<[String]>([])
        let answer = Mutex(false)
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
        let channels = FfiChannels(slot: slot)

        let finder = FinderModel(root: dir, channels: channels, limit: 2 << 20)
        finder.text = "load"
        await finder.search()
        XCTAssertEqual(finder.phase, .done)
        XCTAssertEqual(finder.result.matches.map(\.path), [file, file])
        await finder.lookUp(word: "load", definition: true)
        XCTAssertEqual(finder.result.matches.map(\.line), [1], "\(finder.phase)")
        await finder.scanTodos()
        XCTAssertEqual(finder.result.matches.map(\.tag), ["TODO"], "\(finder.phase)")

        let cross = WorktreeCrossModel(repo: dir, channels: channels, git: ProcessGitSource())
        await cross.start()
        XCTAssertEqual(cross.pair?.into.branch, "main", "\(cross.sides)")
        let changed = try XCTUnwrap(cross.files.value?.files.first, "\(cross.files)")
        XCTAssertEqual(changed.path, file)
        await cross.select(changed)
        XCTAssertTrue(cross.canTake, "\(cross.patch)")
        let before = try read(dir + "/" + file)

        await cross.take()
        XCTAssertEqual(asked.withLock { $0.count }, 1)
        XCTAssertEqual(try read(dir + "/" + file), before)
        XCTAssertNil(cross.note)

        try put(dir + "/" + file, "uncommitted\n")
        await cross.take()
        XCTAssertEqual(cross.note?.text, L.s("m8.wt.err.dirty"))
        XCTAssertEqual(try read(dir + "/" + file), "uncommitted\n")
        XCTAssertEqual(asked.withLock { $0.count }, 1)

        try sh(dir, ["checkout", "-q", "--", file])
        answer.withLock { $0 = true }
        asked.withLock { $0 = [] }
        await cross.take()
        XCTAssertEqual(asked.withLock { $0.count }, 1)
        XCTAssertEqual(try read(dir + "/" + file), "pub fn load() {}\n// từ nhánh x\n", cross.note?.text ?? "")
        XCTAssertEqual(try sh(dir, ["show", "HEAD:" + file]) + "\n", before)
        print("confirm:", asked.withLock { $0.first ?? "" })
    }
}
