import XCTest
import AppKit
@testable import OrreryBridge
import OrreryUI
@testable import FeatureGit

private func ref(_ name: String, kind: String = "heads", upstream: String? = nil, ahead: Int? = nil, behind: Int? = nil, gone: Bool? = nil) -> GitLogRef {
    GitLogRef(ref: "refs/\(kind)/\(name)", name: name, hash: "h-" + name, upstream: upstream, ahead: ahead, behind: behind, gone: gone)
}

private func sample() -> GitLogRefs {
    GitLogRefs(
        local: [ref("main", upstream: "origin/main", ahead: 1, behind: 2), ref("feat/a"), ref("feat/b", gone: true), ref("fix")],
        remotes: [GitLogRemote(name: "origin", refs: [ref("origin/main", kind: "remotes"), ref("origin/feat/a", kind: "remotes")])],
        tags: [ref("v1", kind: "tags"), ref("rel/v2", kind: "tags")],
        me: nil
    )
}

final class LogRefTreeTests: XCTestCase {
    func ids(_ nodes: [LogRefNode]) -> [String] { LogRefTree.flatten(nodes).map(\.id) }

    func testSectionsAndGrouping() {
        let nodes = LogRefTree.build(sample(), headBranch: "main", filter: "", opts: LogRefOptions())
        XCTAssertEqual(nodes.map(\.id), ["head", "local", "remote", "tags"])
        let local = nodes[1].children ?? []
        XCTAssertEqual(local.map(\.id), ["r:refs/heads/main", "r:refs/heads/fix", "local/feat"])
        XCTAssertEqual(local.last?.children?.map(\.title), ["a", "b"])
        XCTAssertEqual(local.first?.current, true)
        XCTAssertEqual(local.first?.ahead, 1)
        XCTAssertEqual(local.first?.behind, 2)
        XCTAssertEqual(local.first?.tracked, true)
        let remote = nodes[2].children ?? []
        XCTAssertEqual(remote.map(\.id), ["remote/origin"])
        XCTAssertEqual(remote[0].children?.map(\.id), ["r:refs/remotes/origin/main", "remote/origin/feat"])
        XCTAssertEqual(remote[0].children?.first?.title, "main")
        XCTAssertEqual(nodes[3].children?.map(\.id), ["r:refs/tags/v1", "tags/rel"])
    }

    func testFlatWhenNotGrouped() {
        let nodes = LogRefTree.build(sample(), headBranch: nil, filter: "", opts: LogRefOptions(group: false))
        XCTAssertEqual(nodes[1].children?.map(\.title), ["main", "feat/a", "feat/b", "fix"])
        XCTAssertEqual(nodes[2].children?[0].children?.map(\.title), ["main", "feat/a"])
    }

    func testTagsHidden() {
        let nodes = LogRefTree.build(sample(), headBranch: nil, filter: "", opts: LogRefOptions(tags: false))
        XCTAssertEqual(nodes.map(\.id), ["head", "local", "remote"])
    }

    func testFavoritesFirstAmongDirect() {
        let nodes = LogRefTree.build(sample(), headBranch: "main", filter: "", opts: LogRefOptions(favorites: ["refs/heads/fix"]))
        XCTAssertEqual(nodes[1].children?.map(\.id).first, "r:refs/heads/fix")
        XCTAssertEqual(nodes[1].children?.first?.favorite, true)
    }

    func testFilterDropsEmptySectionsAndKeepsFolders() {
        let nodes = LogRefTree.build(sample(), headBranch: nil, filter: "  FEAT ", opts: LogRefOptions())
        XCTAssertEqual(nodes.map(\.id), ["head", "local", "remote"])
        XCTAssertEqual(ids(nodes).filter { $0.hasPrefix("r:") }, ["r:refs/heads/feat/a", "r:refs/heads/feat/b", "r:refs/remotes/origin/feat/a"])
        XCTAssertEqual(LogRefTree.build(sample(), headBranch: nil, filter: "zzz", opts: LogRefOptions()).map(\.id), ["head"])
    }

    func testExpandableIdsAndGone() {
        let nodes = LogRefTree.build(sample(), headBranch: nil, filter: "", opts: LogRefOptions())
        XCTAssertEqual(LogRefTree.expandableIDs(nodes), ["local", "local/feat", "remote", "remote/origin", "remote/origin/feat", "tags", "tags/rel"])
        XCTAssertEqual(LogRefTree.find(nodes, id: "r:refs/heads/feat/b")?.gone, true)
        XCTAssertTrue(LogRefTree.find(nodes, id: "r:refs/remotes/origin/main")?.isBranch == true)
        XCTAssertFalse(LogRefTree.find(nodes, id: "r:refs/tags/v1")?.isBranch == true)
    }

    func testRemoteHeadSymrefIsNotBranch() {
        var n = LogRefNode(id: "r:refs/remotes/origin/HEAD", kind: .ref, title: "HEAD", ref: "refs/remotes/origin/HEAD", refKind: "remote")
        XCTAssertFalse(n.isBranch)
        n.ref = "refs/remotes/origin/main"
        XCTAssertTrue(n.isBranch)
    }
}

final class LogKeyTests: XCTestCase {
    let open = LogKeyContext(diffOpen: true, diffFull: false, typing: false, inTable: false)

    func act(_ code: UInt16, _ chars: String, _ flags: NSEvent.ModifierFlags = [], _ ctx: LogKeyContext? = nil) -> LogKeyAction? {
        LogKey.action(keyCode: code, chars: chars, flags: flags, ctx ?? open)
    }

    func testBlockKeys() {
        XCTAssertEqual(act(38, "j"), .stepBlock(1))
        XCTAssertEqual(act(40, "k"), .stepBlock(-1))
        XCTAssertEqual(act(98, "", [.function]), .stepBlock(1))
        XCTAssertEqual(act(98, "", [.function, .shift]), .stepBlock(-1))
    }

    func testFileAndCommitKeys() {
        XCTAssertEqual(act(30, "]"), .stepFile(1))
        XCTAssertEqual(act(33, "["), .stepFile(-1))
        XCTAssertEqual(act(126, "", [.option, .function]), .stepCommit(-1))
        XCTAssertEqual(act(125, "", [.option]), .stepCommit(1))
    }

    func testTypingBlocksEverything() {
        var ctx = open
        ctx.typing = true
        for (code, c) in [(UInt16(38), "j"), (98, ""), (30, "]")] { XCTAssertNil(act(code, c, [], ctx)) }
    }

    func testModifiersBlockPlainKeys() {
        XCTAssertNil(act(38, "j", [.command]))
        XCTAssertNil(act(38, "j", [.control]))
        XCTAssertNil(act(38, "j", [.option]))
        XCTAssertNil(act(126, "", [.command, .option]))
    }

    func testClosedDiffOnlyTableRowKeys() {
        let closed = LogKeyContext(diffOpen: false, diffFull: false, typing: false, inTable: false)
        XCTAssertNil(act(38, "j", [], closed))
        XCTAssertNil(act(98, "", [], closed))
        let table = LogKeyContext(diffOpen: false, diffFull: false, typing: false, inTable: true)
        XCTAssertEqual(act(38, "j", [], table), .moveRow(1))
        XCTAssertEqual(act(40, "k", [], table), .moveRow(-1))
    }

    func testTableJKMovesRowsEvenWithDiffOpen() {
        var ctx = open
        ctx.inTable = true
        XCTAssertEqual(act(38, "j", [], ctx), .moveRow(1))
        XCTAssertEqual(act(98, "", [], ctx), .stepBlock(1))
    }

    func testEscapeClosesOnlyFull() {
        XCTAssertNil(act(53, ""))
        var full = open
        full.diffFull = true
        XCTAssertEqual(act(53, "", [], full), .closeFull)
        XCTAssertNil(act(53, "", [.shift], full))
    }
}

@MainActor
final class GitLogRefsModelTests: XCTestCase {
    var repo = ""
    var model: GitLogModel!
    var refs: GitLogRefsModel { model.refsModel }

    override func setUp() async throws {
        repo = try LogRepo.make()
        model = GitLogModel(repo: repo, defaults: UserDefaults(suiteName: "gitlogrefs-\(UUID().uuidString)")!)
    }

    override func tearDown() async throws {
        model.stop()
        try? FileManager.default.removeItem(atPath: repo)
    }

    func until(_ what: String, timeout: TimeInterval = 10, _ cond: @escaping () -> Bool) async {
        let end = Date().addingTimeInterval(timeout)
        while !cond(), Date() < end { try? await Task.sleep(for: .milliseconds(25)) }
        XCTAssertTrue(cond(), what)
    }

    func loaded() async {
        model.start()
        await until("rows") { self.model.rows.count == 4 && !self.model.snap.loading && self.refs.refs != nil }
    }

    func branches() -> [String] { (model.snap.refs?.local ?? []).map(\.name).sorted() }

    func testTreeFromSnapshotAndDefaultFavorite() async {
        await loaded()
        let ids = LogRefTree.flatten(refs.nodes).map(\.id)
        XCTAssertTrue(ids.contains("r:refs/heads/main"))
        XCTAssertTrue(ids.contains("r:refs/heads/side"))
        XCTAssertTrue(refs.favorites.contains("refs/heads/main"))
        XCTAssertEqual(LogRefTree.find(refs.nodes, id: "r:refs/heads/main")?.current, true)
    }

    func testPickFiltersAndTogglesOff() async {
        await loaded()
        refs.select("r:refs/heads/side")
        await until("side only") { self.model.rows.count == 2 && !self.model.snap.loading }
        XCTAssertEqual(refs.pickedID, "r:refs/heads/side")
        refs.activate(LogRefTree.find(refs.nodes, id: "r:refs/heads/side")!)
        await until("all again") { self.model.rows.count == 4 && !self.model.snap.loading }
        XCTAssertNil(refs.pickedID)
    }

    func testFavoriteToggleIsPersistedPerRepo() async {
        await loaded()
        refs.select("r:refs/heads/side")
        refs.toggleFavorite()
        XCTAssertTrue(refs.favorites.contains("refs/heads/side"))
        let stored = LogRefsPrefs.readFavorites(model.defaults, repo: refs.root, local: [])
        XCTAssertTrue(stored.contains("refs/heads/side"))
        XCTAssertEqual(LogRefsPrefs.readFavorites(model.defaults, repo: "/other", local: []), [])
        refs.toggleFavorite()
        XCTAssertFalse(refs.favorites.contains("refs/heads/side"))
    }

    func testViewPrefsRoundTrip() async {
        let d = UserDefaults(suiteName: "gitlogview-\(UUID().uuidString)")!
        XCTAssertTrue(LogRefsPrefs.readView(d).group)
        LogRefsPrefs.writeView(d, group: false, tags: true)
        XCTAssertFalse(LogRefsPrefs.readView(d).group)
        XCTAssertTrue(LogRefsPrefs.readView(d).tags)
    }

    func testCompareSwapClear() async {
        await loaded()
        refs.select("r:refs/heads/side")
        await until("filtered") { self.model.rows.count == 2 && !self.model.snap.loading }
        refs.compare()
        await until("compare set") { self.model.filters.notRef == "refs/heads/main" && self.model.filters.branch == "refs/heads/side" }
        refs.swapCompare()
        await until("swapped") { self.model.filters.branch == "refs/heads/main" && self.model.filters.notRef == "refs/heads/side" }
        refs.clearCompare()
        await until("cleared") { (self.model.filters.notRef ?? "").isEmpty && self.model.filters.branch == "refs/heads/side" }
    }

    func testCreateSwitchAndDeleteBranch() async {
        await loaded()
        refs.select("r:refs/heads/side")
        refs.askNewBranch()
        XCTAssertEqual(refs.newBranch?.base, "refs/heads/side")
        refs.newBranch?.name = "topic"
        refs.newBranch?.checkout = false
        await refs.submitNewBranch()
        XCTAssertNotEqual(refs.notice?.error, true)
        await until("topic listed") { self.branches().contains("topic") }
        XCTAssertEqual(model.snap.head?.branch, "main")
        refs.select("r:refs/heads/topic")
        XCTAssertTrue(refs.canDelete)
        refs.askDelete()
        XCTAssertEqual(refs.confirmDelete?.name, "topic")
        await refs.confirmDeletion()
        await until("topic gone") { !self.branches().contains("topic") }
    }

    func testInvalidBranchNameIsRejected() async {
        await loaded()
        refs.askNewBranch()
        refs.newBranch?.name = "bad name"
        await refs.submitNewBranch()
        XCTAssertEqual(refs.notice?.error, true)
        XCTAssertNotNil(refs.newBranch)
        XCTAssertFalse(branches().contains("bad name"))
    }

    func testCurrentBranchCannotBeDeleted() async {
        await loaded()
        refs.select("r:refs/heads/main")
        XCTAssertFalse(refs.canDelete)
        XCTAssertFalse(refs.canCompare)
        refs.askDelete()
        XCTAssertNil(refs.confirmDelete)
    }

    func testNavigateRevealsCommit() async {
        await loaded()
        refs.select("r:refs/heads/side")
        await until("filtered") { self.model.rows.count == 2 && !self.model.snap.loading }
        model.clearFilters()
        await until("all") { self.model.rows.count == 4 && !self.model.snap.loading }
        refs.navigate()
        await until("selected side tip") { self.model.selected == self.model.snap.refs?.local.first { $0.name == "side" }?.hash }
        XCTAssertNil(refs.notice)
    }

    func testCollapseAndExpandKeepSetConsistent() async {
        await loaded()
        refs.collapseAll()
        XCTAssertTrue(refs.expanded.isEmpty)
        refs.expandAll()
        XCTAssertEqual(refs.expanded, Set(LogRefTree.expandableIDs(refs.nodes)))
        refs.setExpanded([])
        XCTAssertEqual(refs.collapsed, Set(LogRefTree.expandableIDs(refs.nodes)))
        refs.filter = "side"
        XCTAssertEqual(refs.expanded, Set(LogRefTree.expandableIDs(refs.nodes)))
    }
}

final class GitBranchOpsTests: XCTestCase {
    var dirs: [String] = []

    override func tearDown() {
        for d in dirs { try? FileManager.default.removeItem(atPath: d) }
        dirs = []
    }

    func make() throws -> (work: String, remote: String, other: String) {
        let base = NSTemporaryDirectory() + "orrery-ops-\(UUID().uuidString)"
        try FileManager.default.createDirectory(atPath: base, withIntermediateDirectories: true)
        dirs.append(base)
        let remote = base + "/remote.git"
        let work = base + "/work"
        let other = base + "/other"
        try LogRepo.git(base, "init", "-q", "--bare", "-b", "main", remote)
        try LogRepo.git(base, "init", "-q", "-b", "main", work)
        try LogRepo.write(work, "a.txt", "one\n")
        try LogRepo.git(work, "add", ".")
        try LogRepo.git(work, "commit", "-q", "-m", "first")
        try LogRepo.git(work, "branch", "side")
        try LogRepo.git(work, "remote", "add", "origin", remote)
        try LogRepo.git(work, "push", "-q", "origin", "main", "side")
        try LogRepo.git(work, "branch", "-q", "-u", "origin/main", "main")
        try LogRepo.git(work, "branch", "-q", "-u", "origin/side", "side")
        try LogRepo.git(base, "clone", "-q", remote, other)
        return (work, remote, other)
    }

    func head(_ dir: String, _ ref: String) throws -> String {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "/usr/bin/env")
        p.arguments = ["git", "-C", dir, "rev-parse", "--verify", "-q", ref]
        let out = Pipe()
        p.standardOutput = out
        try p.run()
        p.waitUntilExit()
        return String(decoding: out.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
    }

    func testFetchUpdateCurrentAndOtherBranch() async throws {
        let (work, _, other) = try make()
        try LogRepo.git(other, "checkout", "-q", "main")
        try LogRepo.write(other, "m.txt", "m\n")
        try LogRepo.git(other, "add", ".")
        try LogRepo.git(other, "commit", "-q", "-m", "remote main")
        try LogRepo.git(other, "checkout", "-q", "side")
        try LogRepo.write(other, "s.txt", "s\n")
        try LogRepo.git(other, "add", ".")
        try LogRepo.git(other, "commit", "-q", "-m", "remote side")
        try LogRepo.git(other, "push", "-q", "origin", "main", "side")
        let ops = ProcessGitSource(timeout: 20)
        let mainBefore = try head(work, "main")
        try await ops.fetch(repo: work)
        XCTAssertEqual(try head(work, "main"), mainBefore)
        XCTAssertEqual(try head(work, "origin/side"), try head(other, "side"))
        try await ops.updateBranch(repo: work, name: "side", current: false)
        XCTAssertEqual(try head(work, "side"), try head(other, "side"))
        try await ops.updateBranch(repo: work, name: "main", current: true)
        XCTAssertEqual(try head(work, "main"), try head(other, "main"))
    }

    func testUpdateWithoutUpstreamIsRejected() async throws {
        let (work, _, _) = try make()
        try LogRepo.git(work, "branch", "loose")
        do {
            try await ProcessGitSource(timeout: 20).updateBranch(repo: work, name: "loose", current: false)
            XCTFail("expected rejection")
        } catch GitError.rejected(_) {
        }
    }

    func testCreateAndDelete() async throws {
        let (work, _, _) = try make()
        let ops = ProcessGitSource(timeout: 20)
        try await ops.createBranch(repo: work, name: "feat/x", base: "main", checkout: false)
        XCTAssertEqual(try head(work, "feat/x"), try head(work, "main"))
        try await ops.createBranch(repo: work, name: "feat/y", base: "side", checkout: true)
        XCTAssertEqual(try head(work, "HEAD"), try head(work, "side"))
        do {
            try await ops.deleteBranch(repo: work, name: "feat/y")
            XCTFail("current branch must not be deleted")
        } catch GitError.rejected(_) {
        }
        try await ops.deleteBranch(repo: work, name: "feat/x")
        XCTAssertEqual(try head(work, "feat/x"), "")
    }

    func testInvalidNamesNeverReachGit() async throws {
        let (work, _, _) = try make()
        let ops = ProcessGitSource(timeout: 20)
        for bad in ["", "-x", "a b", "a..b", "HEAD"] {
            do {
                try await ops.createBranch(repo: work, name: bad, base: "main", checkout: false)
                XCTFail("accepted \(bad)")
            } catch GitError.invalidName {}
        }
        do {
            try await ops.createBranch(repo: work, name: "ok", base: "--evil", checkout: false)
            XCTFail("accepted option base")
        } catch GitError.invalidName {}
    }
}
