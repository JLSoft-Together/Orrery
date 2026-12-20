import XCTest
@testable import OrreryBridge
import OrreryUI
@testable import FeatureGit

enum LogRepo {
    static func make() throws -> String {
        let dir = NSTemporaryDirectory() + "orrery-log-\(UUID().uuidString)"
        try FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
        try git(dir, "init", "-q", "-b", "main")
        try write(dir, "a.txt", "one\n")
        try write(dir, "src/lib.swift", "let x = 1\n")
        try git(dir, "add", ".")
        try git(dir, "commit", "-q", "-m", "first")
        try git(dir, "checkout", "-q", "-b", "side")
        try write(dir, "b.txt", "two\n")
        try git(dir, "add", ".")
        try git(dir, "commit", "-q", "-m", "second")
        try git(dir, "checkout", "-q", "main")
        try write(dir, "a.txt", "one\nmore\n")
        try git(dir, "commit", "-q", "-am", "third")
        try git(dir, "merge", "-q", "--no-ff", "-m", "merge side", "side")
        return dir
    }

    static func write(_ dir: String, _ name: String, _ text: String) throws {
        let path = dir + "/" + name
        try FileManager.default.createDirectory(atPath: (path as NSString).deletingLastPathComponent, withIntermediateDirectories: true)
        try text.write(toFile: path, atomically: true, encoding: .utf8)
    }

    static func git(_ dir: String, _ args: String...) throws {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "/usr/bin/env")
        p.arguments = ["git", "-C", dir, "-c", "user.name=T", "-c", "user.email=t@x.y"] + args
        p.standardOutput = FileHandle.nullDevice
        p.standardError = FileHandle.nullDevice
        try p.run()
        p.waitUntilExit()
        XCTAssertEqual(p.terminationStatus, 0, "git \(args)")
    }
}

final class GitLogLayoutTests: XCTestCase {
    func graphRow(lane: Int, edges: [(Int, Int, Int, String)]) -> GitGraphRow {
        GitGraphRow(lane: lane, color: 0, edges: edges.map { GitGraphEdge(from: $0.0, to: $0.1, color: $0.2, half: $0.3) }, width: 2)
    }

    func testLaneGeometry() {
        XCTAssertEqual(GraphCellLayout.lane, 11)
        XCTAssertEqual(GraphCellLayout.x(0), 11)
        XCTAssertEqual(GraphCellLayout.x(2), 11 + 22)
        XCTAssertEqual(GraphCellLayout.x(99), GraphCellLayout.x(29))
        XCTAssertEqual(GraphCellLayout.width(lanes: 1), 22)
        XCTAssertEqual(GraphCellLayout.width(lanes: 3), 22 + 22)
        XCTAssertEqual(GraphCellLayout.width(lanes: 500), GraphCellLayout.width(lanes: 30))
    }

    func testSegmentsHalvesAndCurves() {
        let row = graphRow(lane: 0, edges: [(0, 0, 0, "top"), (0, 1, 1, "bottom")])
        let segs = GraphCellLayout.segments(row, height: 24)
        XCTAssertEqual(segs.count, 2)
        XCTAssertEqual(segs[0].y0, 0)
        XCTAssertEqual(segs[0].y1, 12)
        XCTAssertTrue(segs[0].straight)
        XCTAssertEqual(segs[1].y0, 12)
        XCTAssertEqual(segs[1].y1, 24)
        XCTAssertFalse(segs[1].straight)
    }

    func testSegmentsDedupePastMaxLanes() {
        let row = graphRow(lane: 0, edges: [(40, 40, 3, "top"), (41, 41, 3, "top"), (30, 30, 3, "top"), (2, 2, 3, "top")])
        XCTAssertEqual(GraphCellLayout.segments(row, height: 24).count, 2)
        let colors = Set([3, 8]).count
        XCTAssertEqual(GraphCellLayout.segments(graphRow(lane: 0, edges: [(1, 1, 3, "top"), (1, 1, 8, "top")]), height: 24).count, 1)
        XCTAssertEqual(colors, 2)
    }

    func testDotCentered() {
        let p = GraphCellLayout.dot(graphRow(lane: 1, edges: []), height: 24)
        XCTAssertEqual(p.x, 22)
        XCTAssertEqual(p.y, 12)
    }

    func testFileTreeGroupsAndSorts() {
        let files = ["src/b.rs", "src/a.rs", "README.md", "src/deep/c.rs"].map { GitCommitFile(path: $0, origPath: nil, kind: "modified", added: 1, removed: 0, binary: false) }
        let tree = LogFileTree.build(files)
        XCTAssertEqual(tree.map(\.id), ["d:src", "f:README.md"])
        let src = tree[0]
        XCTAssertEqual(src.count, 3)
        XCTAssertEqual(LogFileTree.fileCount(src), 3)
        XCTAssertEqual(src.children?.map(\.name), ["deep", "a.rs", "b.rs"])
        XCTAssertEqual(LogFileTree.dirIDs(tree), ["d:src", "d:src/deep"])
    }

    func testRelativePaths() {
        XCTAssertEqual(GitLogPaths.relative(root: "/w/r", abs: "/w/r/src/a.rs"), "src/a.rs")
        XCTAssertEqual(GitLogPaths.relative(root: "/w/r/", abs: "/w/r/a.rs"), "a.rs")
        XCTAssertNil(GitLogPaths.relative(root: "/w/r", abs: "/w/rx/a.rs"))
        XCTAssertNil(GitLogPaths.relative(root: "/w/r", abs: "/other/a.rs"))
    }

    func testSplitMetrics() {
        XCTAssertEqual(GitLogMetrics.clampFraction(0.01), 0.2)
        XCTAssertEqual(GitLogMetrics.clampFraction(0.99), 0.8)
        XCTAssertEqual(GitLogMetrics.moved(0.5, by: 50, total: 500), 0.6, accuracy: 0.0001)
        XCTAssertEqual(GitLogMetrics.moved(0.5, by: 50, total: 0), 0.5)
        XCTAssertEqual(GitLogMetrics.clampSide(900, total: 1600), 720)
        XCTAssertEqual(GitLogMetrics.clampSide(10, total: 1600), 200)
    }

    func testCommandParsing() {
        let json = #"[{"t":"refs","run":3,"path":"/r"},{"t":"page","run":4,"root":"/r","query":{"skip":0},"append":true},{"t":"debounce","ms":250},{"t":"cancelDebounce"},{"t":"watch","root":"/r"},{"t":"bogus"}]"#
        let cmds = GitLogCmd.parse(json)
        XCTAssertEqual(cmds.map(\.kind), [.refs, .page, .debounce, .cancelDebounce, .watch])
        XCTAssertEqual(cmds[0].run, 3)
        XCTAssertTrue(cmds[1].append)
        XCTAssertEqual(cmds[2].ms, 250)
        XCTAssertEqual(GitLogCmd.parse("not json"), [])
    }

    func testFilterPatchClears() {
        let p = GitLogFilters.clearPatch
        XCTAssertEqual(Set(p.keys), ["text", "branch", "notRef", "author", "date", "from", "to", "paths"])
        var f = GitLogFilters()
        XCTAssertFalse(f.hasAny)
        f.date = "7d"
        XCTAssertTrue(f.hasAny)
        f.date = "any"
        f.paths = ["a"]
        XCTAssertTrue(f.hasAny)
    }
}

@MainActor
final class GitLogModelTests: XCTestCase {
    var repo = ""
    var model: GitLogModel!

    override func setUp() async throws {
        repo = try LogRepo.make()
        model = GitLogModel(repo: repo, defaults: UserDefaults(suiteName: "gitlog-\(UUID().uuidString)")!)
    }

    override func tearDown() async throws {
        model.stop()
        try? FileManager.default.removeItem(atPath: repo)
    }

    func until(_ what: String, timeout: TimeInterval = 8, _ cond: @escaping () -> Bool) async {
        let end = Date().addingTimeInterval(timeout)
        while !cond(), Date() < end { try? await Task.sleep(for: .milliseconds(25)) }
        XCTAssertTrue(cond(), what)
    }

    func row(_ subject: String) -> GitLogRow { model.rows.first { $0.subject == subject }! }

    func loaded() async {
        model.start()
        await until("rows") { self.model.rows.count == 4 && !self.model.snap.loading && self.model.detail != nil }
    }

    func testLoadsGraphAndSelectsHead() async {
        await loaded()
        XCTAssertEqual(model.rows.first?.subject, "merge side")
        XCTAssertEqual(model.rows.last?.subject, "first")
        XCTAssertEqual(Set(model.rows.map(\.subject)), ["merge side", "third", "second", "first"])
        XCTAssertEqual(model.selected, model.rows[0].hash)
        XCTAssertEqual(model.rows[0].parents, 2)
        XCTAssertTrue(model.rows[0].merge)
        XCTAssertEqual(model.headHash, model.rows[0].hash)
        XCTAssertFalse(model.flat)
        XCTAssertGreaterThanOrEqual(model.snap.lanes, 2)
        XCTAssertTrue(model.rows[0].labels.contains { $0.name == "main" })
        XCTAssertEqual(model.empty, .none)
    }

    func testFilterGoesFlatAndClears() async {
        await loaded()
        model.setFilters(["text": "second"])
        await until("flat") { self.model.rows.count == 1 && self.model.flat }
        XCTAssertEqual(model.rows[0].subject, "second")
        XCTAssertTrue(model.filters.hasAny)
        model.clearFilters()
        await until("restored") { self.model.rows.count == 4 && !self.model.flat }
        XCTAssertFalse(model.filters.hasAny)
    }

    func testEmptyFilterResult() async {
        await loaded()
        model.setFilters(["text": "zzz-no-such-commit"])
        await until("empty") { self.model.rows.isEmpty && !self.model.snap.loading }
        XCTAssertEqual(model.empty, .filtered)
    }

    func testBranchFilter() async {
        await loaded()
        let side = model.snap.refs?.local.first { $0.name == "side" }
        XCTAssertNotNil(side)
        model.pick("branch", side?.ref)
        await until("side only") { self.model.rows.count == 2 && !self.model.snap.loading }
        XCTAssertEqual(model.rows.map(\.subject), ["second", "first"])
        XCTAssertEqual(model.branchOptions().filter { $0.value == side?.ref }.count, 1)
    }

    func testSelectLoadsDetailAndFiles() async {
        await loaded()
        let second = row("second")
        model.select(second.hash)
        await until("detail") { self.model.detail?.hash == second.hash }
        XCTAssertEqual(model.files.map(\.path), ["b.txt"])
        XCTAssertEqual(model.files[0].letter, "A")
        XCTAssertEqual(model.detail?.message, "second")
        let at = model.selectedIndex!
        XCTAssertTrue(model.hasNewer)
        XCTAssertTrue(model.hasOlder)
        model.stepCommit(-1)
        await until("step") { self.model.selected == self.model.rows[at - 1].hash }
    }

    func testPreviewShowsDiffOfFirstFile() async {
        await loaded()
        await until("diff") { self.model.diffPhase == .ready }
        XCTAssertEqual(model.shown?.path, model.files.first?.path)
        XCTAssertGreaterThan(model.blockCount, 0)
        XCTAssertFalse(model.diffItems.isEmpty)
        model.togglePreview()
        XCTAssertNil(model.shown)
        XCTAssertFalse(model.diffOpen)
        model.togglePreview()
        XCTAssertNotNil(model.shown)
    }

    func testOpenCommitGoesFullAndSplit() async {
        await loaded()
        let second = row("second")
        model.openCommit(second.hash)
        await until("full") { self.model.diffFull && self.model.shown?.path == "b.txt" && self.model.diffPhase == .ready }
        model.setDiffLayout(.split)
        await until("split") { !self.model.diffSplit.right.isEmpty && self.model.diffPhase == .ready }
        XCTAssertEqual(model.blockCount, model.diffSplit.blocks.count)
        XCTAssertTrue(model.rootCommit == false)
        model.closeFull()
        XCTAssertFalse(model.diffFull)
    }

    func testRootCommitDiff() async {
        await loaded()
        let first = row("first")
        model.openCommit(first.hash)
        await until("root diff") { self.model.diffFull && self.model.diffPhase == .ready }
        XCTAssertTrue(model.rootCommit)
        XCTAssertEqual(Set(model.files.map(\.path)), ["a.txt", "src/lib.swift"])
        model.stepFile(1)
        XCTAssertEqual(model.selectedPath, model.files[min(1, model.files.count - 1)].path)
    }

    func testContainsBranches() async {
        await loaded()
        model.findBranches()
        await until("branches") { if case .found = self.model.branches { true } else { false } }
        if case .found(let list) = model.branches { XCTAssertTrue(list.contains("main")) }
        model.select(model.rows[1].hash)
        XCTAssertEqual(model.branches, .idle)
    }

    func testMenusAreReadOnlyCopyActions() async {
        await loaded()
        let h = model.rows[0].hash
        let menu = model.commitMenu(h)
        XCTAssertEqual(menu.count, 3)
        XCTAssertEqual(menu.map(\.destructive), [false, false, false])
        menu[0].run()
        XCTAssertEqual(NSPasteboard.general.string(forType: .string), h)
        menu[1].run()
        XCTAssertEqual(NSPasteboard.general.string(forType: .string), "merge side")
        let f = GitCommitFile(path: "a.txt", origPath: nil, kind: "modified", added: 1, removed: 0, binary: false)
        XCTAssertEqual(model.fileMenu(f).count, 2)
        model.openCurrent = { _ in }
        XCTAssertEqual(model.fileMenu(f).count, 3)
        XCTAssertEqual(model.fileMenu(GitCommitFile(path: "x", origPath: nil, kind: "deleted", added: nil, removed: nil, binary: nil)).count, 2)
    }

    func testPathFilterOutsideRepoNotes() async {
        await loaded()
        model.addPath("/elsewhere/file.txt")
        XCTAssertEqual(model.note?.error, true)
        model.addPath(model.snap.root! + "/a.txt")
        await until("path") { self.model.filters.paths == ["a.txt"] }
        await until("flat path") { self.model.flat && !self.model.snap.loading }
        model.removePath("a.txt")
        await until("unpath") { self.model.filters.paths.isEmpty }
    }

    func testBrokenRepoReportsFatal() async {
        let broken = GitLogModel(repo: "/nonexistent-orrery-log-dir", defaults: UserDefaults(suiteName: "gitlog-\(UUID().uuidString)")!)
        broken.start()
        await until("fatal") { broken.fatal != nil }
        XCTAssertTrue(broken.rows.isEmpty)
        broken.stop()
    }

    func testNeverWritesToRepo() async throws {
        let before = try Self.heads(repo)
        await loaded()
        model.openCommit(row("second").hash)
        await until("diff") { self.model.diffFull && self.model.diffPhase == .ready }
        model.findBranches()
        model.reload()
        await until("reloaded") { self.model.rows.count == 4 && !self.model.snap.loading }
        XCTAssertEqual(try Self.heads(repo), before)
    }

    static func heads(_ dir: String) throws -> String {
        let p = Process()
        let pipe = Pipe()
        p.executableURL = URL(fileURLWithPath: "/usr/bin/env")
        p.arguments = ["git", "-C", dir, "for-each-ref", "--format=%(refname) %(objectname)"]
        p.standardOutput = pipe
        try p.run()
        let data = pipe.fileHandleForReading.readDataToEndOfFile()
        p.waitUntilExit()
        return String(data: data, encoding: .utf8) ?? ""
    }
}
