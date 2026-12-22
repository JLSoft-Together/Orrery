import XCTest
import AppKit
import Synchronization
@testable import OrreryBridge
@preconcurrency import OrreryFFI
@testable import AppShell
@testable import FeatureFiles
@testable import FeatureGit
@testable import OrreryUI

@MainActor
final class GitM2bCoreLiveTests: XCTestCase {
    private let git = "/usr/bin/git"

    @discardableResult
    private func sh(_ dir: String, _ args: [String]) throws -> String {
        let base = ["-C", dir, "-c", "user.email=t@t", "-c", "user.name=Ann", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"]
        let out = try ProcessGitSource.execute(git, base + args, timeout: 20, cap: 1 << 16)
        return String(decoding: out.1, as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private func put(_ path: String, _ text: String) throws {
        try text.write(toFile: path, atomically: true, encoding: .utf8)
    }

    private func text(_ path: String) -> String? { try? String(contentsOfFile: path, encoding: .utf8) }

    private func png(_ size: Int) throws -> Data {
        let rep = try XCTUnwrap(NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: size, pixelsHigh: size, bitsPerSample: 8, samplesPerPixel: 4,
            hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0
        ))
        return try XCTUnwrap(rep.representation(using: .png, properties: [:]))
    }

    private func body(_ first: String, _ last: String) -> String {
        ([first] + (2...19).map { "line \($0)" } + [last]).joined(separator: "\n") + "\n"
    }

    func testCheckpointsBlameAndPictureAgainstTheRealCoreInATemporaryRepo() async throws {
        try XCTSkipUnless(FileManager.default.isExecutableFile(atPath: git))
        let base = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-mac-m2b-\(UUID().uuidString.prefix(8))")
        try FileManager.default.createDirectory(at: base.appendingPathComponent("data/claude/projects"), withIntermediateDirectories: true)
        let root = base.resolvingSymlinksInPath().path
        let dir = root + "/repo"
        try FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
        setenv("GIT_CONFIG_GLOBAL", "/dev/null", 1)
        setenv("GIT_CONFIG_NOSYSTEM", "1", 1)
        defer {
            unsetenv("GIT_CONFIG_GLOBAL")
            unsetenv("GIT_CONFIG_NOSYSTEM")
            try? FileManager.default.removeItem(at: base)
        }
        try sh(dir, ["init", "-q", "-b", "main"])
        for (k, v) in [("user.email", "t@t"), ("user.name", "Ann"), ("commit.gpgsign", "false"), ("core.hooksPath", "/dev/null")] {
            try sh(dir, ["config", k, v])
        }
        let file = dir + "/a.txt"
        try put(file, body("one", "twenty"))
        try png(4).write(to: URL(fileURLWithPath: dir + "/pic.png"))
        try sh(dir, ["add", "."])
        try sh(dir, ["commit", "-q", "-m", "init"])

        CoreEnv.apply([
            "CCM_DATA_DIR": root + "/data", "CCM_PORT": String(Int.random(in: 47100...47900)), "CLAUDE_CONFIG_DIR": root + "/data/claude",
            "CCM_CODEX": "0", "CCM_VERIFY_PROCESSES": "0",
        ])
        let asked = Mutex(0)
        let answer = Mutex(true)
        var hooks = MacUiHooks(show: {}, settings: {}, quit: {})
        hooks.badge = { _, _ in }
        hooks.attention = { _ in }
        hooks.confirm = { req in
            asked.withLock { $0 += 1 }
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
        let defaults = UserDefaults(suiteName: "git-m2b-\(UUID().uuidString)")!

        let desk = EditorDesk(hub: hub)
        let files = FilesModel(root: dir, source: LocalFileSource(), desk: desk)
        await files.start()
        try put(file, body("one", "twenty") + "not committed\n")
        await files.open(file)
        await files.toggleBlame()
        XCTAssertNil(files.blame?.error)
        let notes = try XCTUnwrap(files.blame?.notes)
        XCTAssertEqual(notes.count, 21)
        XCTAssertTrue(notes[0].text.hasPrefix("Ann, "), notes[0].text)
        XCTAssertEqual(notes[1].text, "")
        XCTAssertTrue(notes[0].tip.contains("init"))
        XCTAssertEqual(notes[20].text, L.s("files.m2b.blame.uncommitted"))
        files.close()
        try put(file, body("one", "twenty"))

        let changes = ChangesModel(repo: dir, git: ProcessGitSource(), defaults: defaults, channels: channels)
        try png(8).write(to: URL(fileURLWithPath: dir + "/pic.png"))
        await changes.load()
        await changes.select("pic.png")
        XCTAssertEqual(changes.picture?.loading, false)
        XCTAssertEqual(changes.picture?.old.image?.representations.first?.pixelsWide, 4, "\(String(describing: changes.picture?.old))")
        XCTAssertEqual(changes.picture?.new.image?.representations.first?.pixelsWide, 8, "\(String(describing: changes.picture?.new))")
        try sh(dir, ["checkout", "-q", "--", "pic.png"])

        await changes.openCheckpoints()
        var cp = try XCTUnwrap(changes.checkpoints)
        XCTAssertNil(cp.error)
        XCTAssertEqual(cp.on, false)
        cp.askToggle()
        await cp.toggle()
        XCTAssertEqual(cp.on, true, cp.note?.text ?? "")
        changes.closeCheckpoints()

        func take(_ label: String) async throws {
            let reply = await channels.call("ccm:cp-take", [.object(["root": .string(dir), "label": .string(label)])])
            XCTAssertNotNil(try reply.get()["id"]?.string, "\(reply)")
            try await Task.sleep(for: .milliseconds(1100))
        }
        try await take("before@t1:demo")
        try put(file, body("ONE", "TWENTY"))
        try put(dir + "/added.txt", "new\n")
        try await take("after@t1:demo")

        await changes.load()
        await changes.openCheckpoints()
        cp = try XCTUnwrap(changes.checkpoints)
        XCTAssertNotNil(cp.pair)
        await cp.setScope(.turn)
        XCTAssertEqual(Set(cp.files.map(\.path)), ["a.txt", "added.txt"])
        await cp.openDiff("a.txt")
        XCTAssertEqual(cp.diff?.patch.hunks.count, 2)

        cp.unsaved = { _ in true }
        asked.withLock { $0 = 0 }
        await cp.revertHunk(0)
        XCTAssertEqual(text(file), body("ONE", "TWENTY"))
        XCTAssertEqual(cp.note?.text, L.s("git.m2.unsaved"))
        XCTAssertEqual(asked.withLock { $0 }, 0)
        cp.unsaved = nil

        answer.withLock { $0 = false }
        await cp.revertHunk(0)
        XCTAssertEqual(asked.withLock { $0 }, 1)
        XCTAssertEqual(text(file), body("ONE", "TWENTY"))
        XCTAssertEqual(cp.diff?.patch.hunks.count, 2)

        answer.withLock { $0 = true }
        asked.withLock { $0 = 0 }
        await cp.revertHunk(0)
        XCTAssertEqual(asked.withLock { $0 }, 1)
        XCTAssertEqual(text(file), body("one", "TWENTY"), cp.note?.text ?? "")
        XCTAssertEqual(cp.diff?.patch.hunks.count, 1)

        try put(file, body("one", "typed after viewing"))
        await cp.revertHunk(0)
        XCTAssertEqual(text(file), body("one", "typed after viewing"))
        XCTAssertEqual(cp.note?.text, L.s("git.m2b.cp.hunkStale"))
        XCTAssertEqual(cp.diff?.patch.hunks.count, 1)

        let before = try XCTUnwrap(cp.list.first { $0.label == "before@t1:demo" })
        await cp.pick(before.id)
        XCTAssertEqual(cp.scope, .since)
        XCTAssertEqual(Set(cp.files.map(\.path)), ["a.txt", "added.txt"])
        cp.unsaved = { $0.hasSuffix("/a.txt") }
        await cp.restore("a.txt")
        XCTAssertEqual(text(file), body("one", "typed after viewing"))
        cp.unsaved = nil
        answer.withLock { $0 = false }
        await cp.restore("a.txt")
        XCTAssertEqual(text(file), body("one", "typed after viewing"))
        answer.withLock { $0 = true }
        asked.withLock { $0 = 0 }
        await cp.restore("a.txt")
        XCTAssertEqual(asked.withLock { $0 }, 1)
        XCTAssertEqual(text(file), body("one", "twenty"), cp.note?.text ?? "")
        XCTAssertEqual(cp.files.map(\.path), ["added.txt"])
        changes.closeCheckpoints()
    }
}
