import XCTest
import OrreryUI
import OrreryBridge
@testable import FeaturePalette

@MainActor
final class PaletteTests: XCTestCase {
    func item(_ id: String, _ title: String, _ scope: String, sub: String? = nil) -> PaletteItem {
        PaletteItem(id: id, title: title, subtitle: sub, icon: .search, scope: scope) {}
    }

    func testPrefixSplit() {
        XCTAssertEqual(PaletteKind.split(">new").kind, .commands)
        XCTAssertEqual(PaletteKind.split(">new").text, "new")
        XCTAssertEqual(PaletteKind.split("@rail").kind, .sessions)
        XCTAssertEqual(PaletteKind.split(":orrery").kind, .projects)
        XCTAssertEqual(PaletteKind.split(";").kind, .prompts)
        XCTAssertEqual(PaletteKind.split(";").text, "")
        XCTAssertEqual(PaletteKind.split("#main.rs").kind, .files)
        XCTAssertEqual(PaletteKind.split("#main.rs").text, "main.rs")
        XCTAssertNil(PaletteKind.split("plain").kind)
        XCTAssertEqual(PaletteKind.split("  >x").kind, .commands)
    }

    func testCycleWrapsOverFiveTabs() {
        XCTAssertEqual(PaletteKind.all.cycle(-1), .projects)
        XCTAssertEqual(PaletteKind.sessions.cycle(1), .files)
        XCTAssertEqual(PaletteKind.projects.cycle(1), .all)
        XCTAssertEqual(PaletteKind.prompts.cycle(1), .all)
        XCTAssertEqual(PaletteKind.tabs.map(\.rawValue), ["all", "sessions", "files", "commands", "projects"])
    }

    func testRankingWordStartBeatsInside() {
        let hays = ["Split right", "New terminal", "Theme: Galaxy"].map { PaletteRank.Hay(label: $0) }
        XCTAssertEqual(PaletteRank.rank("t", hays), [1, 2, 0])
        XCTAssertEqual(PaletteRank.rank("gal", hays), [2])
        XCTAssertEqual(PaletteRank.rank("", hays), [0, 1, 2])
        XCTAssertTrue(PaletteRank.rank("zz", hays).isEmpty)
    }

    func testVietnameseFold() {
        let hays = ["Đăng nhập", "Cài đặt"].map { PaletteRank.Hay(label: $0) }
        XCTAssertEqual(PaletteRank.rank("dang", hays), [0])
        XCTAssertEqual(PaletteRank.rank("cai dat", hays), [1])
        XCTAssertEqual(PaletteRank.rank("đăng", hays), [0])
        let decomposed = "a\u{0309}"
        XCTAssertEqual(PaletteRank.rank(decomposed, ["ả x", "b"].map { PaletteRank.Hay(label: $0) }), [0])
    }

    func testFilesMinTwoCharsUnlessScopedAndCap() {
        let files = (0..<80).map { "src/m\($0).rs" }
        XCTAssertTrue(PaletteRank.matchFiles(files, "m", scoped: false).hits.isEmpty)
        let all = PaletteRank.matchFiles(files, "", scoped: true)
        XCTAssertEqual(all.hits.count, 50)
        XCTAssertTrue(all.cut)
        let one = PaletteRank.matchFiles(files, "m7.rs", scoped: false)
        XCTAssertFalse(one.cut)
        XCTAssertEqual(files[one.hits[0]], "src/m7.rs")
    }

    func testCapGroupsAndMoreRows() {
        let vis = Array(0..<9)
        let rows = PaletteRank.cap(vis, section: { _ in .commands })
        XCTAssertEqual(rows.count, 6)
        XCTAssertEqual(rows.last, .more(.commands, 4))
    }

    func commands(_ n: Int) -> [PaletteItem] { (0..<n).map { item("c\($0)", "Cmd \($0)", "commands") } }

    func testAllScopeShowsMoreAndMoreRowSwitchesScope() {
        let m = PaletteModel(items: commands(9) + [item("s1", "Session one", "sessions")], files: [])
        XCTAssertEqual(m.scope, .all)
        XCTAssertEqual(m.rows.count, 7)
        guard case .more(let k, let n) = m.rows[5].kind else { return XCTFail() }
        XCTAssertEqual(k, .commands)
        XCTAssertEqual(n, 4)
        m.activate(5)
        XCTAssertEqual(m.tab, .commands)
        XCTAssertEqual(m.rows.count, 9)
    }

    func testPrefixOverridesTabAndTabCycleClearsPrefix() {
        let m = PaletteModel(items: commands(3) + [item("s1", "Rail", "sessions")], files: [])
        m.query = "@rail"
        XCTAssertEqual(m.scope, .sessions)
        XCTAssertEqual(m.rows.count, 1)
        m.handle(.tab)
        XCTAssertEqual(m.scope, .files)
        XCTAssertEqual(m.query, "rail")
        m.handle(.backTab)
        XCTAssertEqual(m.scope, .sessions)
    }

    func testSelectionKeysWrapAndEnterRuns() {
        var ran: [String] = []
        var closed = 0
        let items = (0..<3).map { i in PaletteItem(id: "c\(i)", title: "Cmd \(i)", icon: .search, scope: "commands") { ran.append("c\(i)") } }
        let m = PaletteModel(items: items, files: [])
        m.dismiss = { closed += 1 }
        XCTAssertEqual(m.selected, 0)
        m.handle(.up)
        XCTAssertEqual(m.selected, 2)
        m.handle(.down)
        m.handle(.down)
        XCTAssertEqual(m.selected, 1)
        m.handle(.submit)
        XCTAssertEqual(ran, ["c1"])
        XCTAssertEqual(closed, 1)
        m.handle(.cancel)
        XCTAssertEqual(closed, 2)
    }

    func testFilesScopeUsesIndexAndOpens() {
        var opened: [String] = []
        let m = PaletteModel(items: commands(1), files: ["a/main.rs", "b/lib.rs", "README.md"])
        m.openFile = { opened.append($0) }
        m.query = "#main"
        XCTAssertEqual(m.scope, .files)
        XCTAssertEqual(m.rows.map(\.kind), [.file("a/main.rs")])
        XCTAssertEqual(m.count(.files), 1)
        m.activate(0)
        XCTAssertEqual(opened, ["a/main.rs"])
    }

    func testAllScopeAddsFilesFromTwoChars() {
        let m = PaletteModel(items: commands(1), files: ["a/main.rs"])
        m.query = "m"
        XCTAssertFalse(m.rows.contains { if case .file = $0.kind { true } else { false } })
        m.query = "ma"
        XCTAssertTrue(m.rows.contains { if case .file = $0.kind { true } else { false } })
    }

    func testSessionBucketOrderAndStableTies() {
        var a = item("a", "Alpha", "sessions"); a.rank = 3
        var b = item("b", "Beta", "sessions"); b.rank = 0
        var c = item("c", "Gamma", "sessions"); c.rank = 1
        var d = item("d", "Delta", "sessions"); d.rank = 0
        let m = PaletteModel(items: [a, b, c, d], files: [])
        m.query = "@"
        XCTAssertEqual(m.rows.compactMap(\.item?.id), ["b", "d", "c", "a"])
    }

    func testBucketMapping() {
        XCTAssertEqual(PaletteBridge.sessionBucket(.waiting), 0)
        XCTAssertEqual(PaletteBridge.sessionBucket(.working), 1)
        XCTAssertEqual(PaletteBridge.sessionBucket(.idle), 2)
        XCTAssertEqual(PaletteBridge.sessionBucket(.done), 2)
        XCTAssertEqual(PaletteBridge.sessionBucket(.stale), 3)
        XCTAssertEqual(PaletteBridge.sessionBucket(.error), 3)
    }

    func testEmptyResult() {
        let m = PaletteModel(items: commands(2), files: [])
        m.query = "zzzz"
        XCTAssertTrue(m.rows.isEmpty)
    }

    func testPaletteChordIsCmdK() {
        XCTAssertEqual(CommandId.palette.shortcut, Shortcut("k", .command))
    }

    func testFileWalkSkipsHeavyDirs() throws {
        let dir = FileManager.default.temporaryDirectory.resolvingSymlinksInPath().appendingPathComponent("pal-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir.appendingPathComponent("src"), withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: dir.appendingPathComponent("node_modules/x"), withIntermediateDirectories: true)
        try Data().write(to: dir.appendingPathComponent("src/a.swift"))
        try Data().write(to: dir.appendingPathComponent("node_modules/x/b.js"))
        defer { try? FileManager.default.removeItem(at: dir) }
        let r = PaletteFiles.walk(root: dir.path)
        XCTAssertEqual(r.files, ["src/a.swift"])
        XCTAssertFalse(r.cut)
        XCTAssertTrue(PaletteFiles.walk(root: dir.path, max: 0).cut)
    }
}
