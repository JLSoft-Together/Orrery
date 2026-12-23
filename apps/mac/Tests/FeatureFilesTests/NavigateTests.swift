import XCTest
import Synchronization
import OrreryBridge
import OrreryUI
@testable import FeatureFiles

private final class SearchFake: Channels, @unchecked Sendable {
    private let state = Mutex<(reply: JSONValue, hold: Bool, waiting: [CheckedContinuation<JSONValue, Never>], log: [JSONValue])>((.object(["ok": .bool(true), "matches": .array([])]), false, [], []))

    func answer(_ v: JSONValue) { state.withLock { $0.reply = v } }
    func hold(_ on: Bool) { state.withLock { $0.hold = on } }
    var log: [JSONValue] { state.withLock { $0.log } }
    var held: Int { state.withLock { $0.waiting.count } }

    func release(_ v: JSONValue) {
        let c = state.withLock { $0.waiting.isEmpty ? nil : $0.waiting.removeFirst() }
        c?.resume(returning: v)
    }

    private let stops = Mutex<[String]>([])
    var stopped: [String] { stops.withLock { $0 } }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        if let query = args.first?["query"], query["cancel"] == .bool(true) {
            stops.withLock { $0.append(query["run"]?.string ?? "") }
            return .success(.object(["ok": .bool(true)]))
        }
        let v: JSONValue = await withCheckedContinuation { c in
            let now = state.withLock { s -> JSONValue? in
                s.log.append(args.first ?? .null)
                if s.hold {
                    s.waiting.append(c)
                    return nil
                }
                return s.reply
            }
            if let now { c.resume(returning: now) }
        }
        return .success(v)
    }
}

private func hit(_ path: String, _ line: Int, _ text: String, col: Int = 1) -> JSONValue {
    .object(["path": .string(path), "line": .number(Double(line)), "col": .number(Double(col)), "text": .string(text)])
}

private func found(_ matches: [JSONValue], truncated: Bool = false) -> JSONValue {
    .object(["ok": .bool(true), "matches": .array(matches), "truncated": .bool(truncated)])
}

@MainActor
private func until(_ what: String = "condition", file: StaticString = #filePath, line: UInt = #line, _ ok: () -> Bool) async {
    for _ in 0..<1000 where !ok() { try? await Task.sleep(for: .milliseconds(5)) }
    XCTAssertTrue(ok(), what, file: file, line: line)
}

final class OutlineTests: XCTestCase {
    private func names(_ path: String, _ text: String) -> [String] {
        (CodeOutline.items(path: path, text: text) ?? []).map { "\(String(repeating: "  ", count: $0.depth))\($0.kind):\($0.name)@\($0.line)" }
    }

    func testSameAnswersAsTheSharedOutlineRules() {
        let ts = ["export interface Opts { a: number }", "/* function hidden() {", "*/", "export class Store {", "  private load(id: string): Promise<void> {", "    if (x) {", "  }", "}", "export async function run() {}", "const add = (a: number, b: number) => a + b"].joined(separator: "\n")
        XCTAssertEqual(names("a.ts", ts), ["type:Opts@1", "klass:Store@4", "  method:load@5", "function:run@9", "function:add@10"])
        XCTAssertEqual(names("a.py", "class A:\n    def go(self):\n        pass\ndef top():\n    pass"), ["klass:A@1", "  method:go@2", "function:top@4"])
        XCTAssertEqual(names("a.kt", "data class User(val id: Int)\nobject Repo {\n    suspend fun load(id: Int): User = TODO()\n}"), ["klass:User@1", "klass:Repo@2", "  function:load@3"])
        XCTAssertEqual(names("a.dart", "class Home extends StatelessWidget {\n  Widget build(BuildContext context) {\n  }\n}"), ["klass:Home@1", "  method:build@2"])
        XCTAssertEqual(names("a.md", "# Title\ntext\n## Part"), ["heading:Title@1", "  heading:Part@3"])
        XCTAssertEqual(names("a.json", "{\n  \"name\": \"x\",\n  \"dev\": { \"a\": 1,\n    \"b\": 2 }\n}"), ["key:name@2", "key:dev@3"])
        XCTAssertEqual(names("a.yml", "name: x\nscripts:\n  dev: y"), ["key:name@1", "key:scripts@2"])
        XCTAssertEqual(names("a.css", ".a, .b {\n}\n@media (x) {\n  .c {\n}"), ["selector:.a, .b@1", "selector:@media (x)@3"])
        XCTAssertEqual(names("a.rs", "pub struct A;\nimpl A {\n    pub fn go(&self) {}\n}\r\nfn top() {}"), ["type:A@2", "  function:go@3", "function:top@5"])
        XCTAssertNil(CodeOutline.items(path: "a.toml", text: "x"))
    }

    func testWordAtTheCursor() {
        let text = "let tên_biến = $store.load(id)\nnext"
        XCTAssertEqual(CodeOutline.word(in: text, at: 6), "tên_biến")
        XCTAssertEqual(CodeOutline.word(in: text, at: 4), "tên_biến")
        XCTAssertEqual(CodeOutline.word(in: text, at: 17), "$store")
        XCTAssertNil(CodeOutline.word(in: "a  b", at: 2))
        XCTAssertNil(CodeOutline.word(in: "a", at: 9))
    }

    func testDeclarationQueryMatchesWithTheRealGit() throws {
        let git = "/usr/bin/git"
        try XCTSkipUnless(FileManager.default.isExecutableFile(atPath: git))
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("m8 tìm \(UUID().uuidString.prefix(8))")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        try "pub fn load() {}\nload();\nfn loader() {}\nexport const load = 1\n".write(to: dir.appendingPathComponent("mã nguồn.rs"), atomically: true, encoding: .utf8)
        func run(_ args: [String]) throws -> (Int32, String) {
            let p = Process()
            p.executableURL = URL(fileURLWithPath: git)
            p.arguments = ["-C", dir.path] + args
            let out = Pipe()
            p.standardOutput = out
            p.standardError = out
            try p.run()
            let data = out.fileHandleForReading.readDataToEndOfFile()
            p.waitUntilExit()
            return (p.terminationStatus, String(decoding: data, as: UTF8.self))
        }
        XCTAssertEqual(try run(["init", "-q"]).0, 0)
        let (code, out) = try run(["grep", "-n", "--untracked", "-E", "-e", CodeOutline.declarationQuery("load")])
        XCTAssertEqual(code, 0, out)
        XCTAssertTrue(out.contains(":1:") && out.contains(":4:"), out)
        XCTAssertFalse(out.contains(":2:") || out.contains(":3:"), out)
    }
}

@MainActor
final class FinderTests: XCTestCase {
    private var root = ""

    override func setUp() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("m8 thư mục \(UUID().uuidString.prefix(8))")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        root = dir.path
        try (1...30).map { "line \($0)" }.joined(separator: "\n").write(toFile: root + "/ghi chú.txt", atomically: true, encoding: .utf8)
        try String(repeating: "x", count: 4000).write(toFile: root + "/big.txt", atomically: true, encoding: .utf8)
    }

    override func tearDown() async throws {
        try? FileManager.default.removeItem(atPath: root)
    }

    private func finder(_ fake: SearchFake, limit: Int = 2000) -> FinderModel {
        FinderModel(root: root, channels: fake, limit: limit)
    }

    func testResultsAreGroupedAndLargeFilesLeftOut() async {
        let fake = SearchFake()
        fake.answer(found([hit("ghi chú.txt", 3, "line 3"), hit("big.txt", 1, "xxx"), hit("ghi chú.txt", 9, "line 9")], truncated: true))
        let f = finder(fake)
        f.text = "line"
        await f.search()
        XCTAssertEqual(f.phase, .done)
        XCTAssertEqual(f.rows.map { $0.match?.line ?? 0 }, [0, 3, 9])
        XCTAssertEqual(f.result.skippedLarge, 1)
        XCTAssertTrue(f.result.truncated)
        f.toggle("ghi chú.txt")
        XCTAssertEqual(f.rows.count, 1)
        XCTAssertEqual(fake.log.first?["dir"]?.string, root)
        XCTAssertEqual(fake.log.first?["query"]?["q"]?.string, "line")
    }

    func testErrorsAndBadInput() async {
        let fake = SearchFake()
        let f = finder(fake)
        for (code, key) in [("not-repo", "m8.find.err.notRepo"), ("bad-query", "m8.find.err.query"), ("no-git", "m8.find.err.noGit"), ("boom", "m8.find.err.failed")] {
            fake.answer(.object(["ok": .bool(false), "error": .string(code)]))
            f.text = "a"
            await f.search()
            XCTAssertEqual(f.phase, .failed(key))
        }
        let asked = fake.log.count
        f.text = String(repeating: "a", count: 501)
        await f.search()
        XCTAssertEqual(f.phase, .failed("m8.find.err.query"))
        XCTAssertEqual(fake.log.count, asked)
        let offline = FinderModel(root: root, channels: nil, limit: 10)
        offline.text = "a"
        await offline.search()
        XCTAssertEqual(offline.phase, .failed("m8.find.err.unavailable"))
    }

    func testStopAndLateRepliesAreDropped() async {
        let fake = SearchFake()
        fake.hold(true)
        let f = finder(fake)
        f.text = "old"
        let first = Task { await f.search() }
        await until { fake.held == 1 }
        f.cancel()
        XCTAssertEqual(f.phase, .idle)
        fake.release(found([hit("ghi chú.txt", 1, "old")]))
        await first.value
        XCTAssertEqual(f.phase, .idle)
        XCTAssertTrue(f.rows.isEmpty)

        let second = Task { await f.search() }
        await until { fake.held == 1 }
        f.text = "new"
        let third = Task { await f.search() }
        await until { fake.held == 2 }
        fake.release(found([hit("ghi chú.txt", 2, "stale")]))
        await second.value
        XCTAssertEqual(f.phase, .busy)
        fake.release(found([hit("ghi chú.txt", 5, "new")]))
        await third.value
        XCTAssertEqual(f.result.matches.map(\.line), [5])
        let runs = fake.log.compactMap { $0["query"]?["run"]?.string }
        XCTAssertEqual(Set(runs).count, 3)
        await until { fake.stopped.count == 2 }
        XCTAssertEqual(fake.stopped, Array(runs.prefix(2)))
        f.cancel()
        f.clear()
        try? await Task.sleep(for: .milliseconds(20))
        XCTAssertEqual(fake.stopped.count, 2)
    }

    func testStoppingTellsTheCoreAndItsCancelledReplyIsQuiet() async {
        let fake = SearchFake()
        fake.hold(true)
        let f = finder(fake)
        f.text = "x"
        let task = Task { await f.search() }
        await until { fake.held == 1 }
        f.cancel()
        await until { fake.stopped.count == 1 }
        fake.release(.object(["ok": .bool(false), "error": .string("cancelled")]))
        await task.value
        XCTAssertEqual(f.phase, .idle)
    }

    func testTodoListFiltersByTag() async {
        let fake = SearchFake()
        fake.answer(found([hit("ghi chú.txt", 1, "// TODO: a", col: 4), hit("ghi chú.txt", 2, "# FIXME b", col: 3), hit("ghi chú.txt", 3, "TODOS only")]))
        let f = finder(fake)
        await f.scanTodos()
        XCTAssertEqual(f.result.matches.map(\.tag), ["TODO", "FIXME"])
        f.pick(tag: "FIXME")
        XCTAssertEqual(f.rows.compactMap { $0.match?.line }, [2])
        XCTAssertEqual(fake.log.first?["query"]?["regex"], .bool(true))
    }

    func testClickingAResultOpensTheFileAtThatLine() async {
        let model = FilesModel(root: root, source: LocalFileSource())
        await model.start()
        await model.open(match: FindMatch(path: "ghi chú.txt", line: 12, text: "line 12"))
        XCTAssertEqual(model.openPath, root + "/ghi chú.txt")
        XCTAssertEqual(model.focusLine, 11)
        await model.jump(path: root + "/ghi chú.txt", line: 20)
        XCTAssertEqual(model.focusLine, 19)
        await model.jump(path: root + "/ghi chú.txt", line: 999)
        XCTAssertNil(model.focusLine)
    }

    func testOutlineFollowsTheOpenFileAndGotoNeedsTheEditor() async throws {
        try "fn a() {}\nfn b() {}\n".write(toFile: root + "/a.rs", atomically: true, encoding: .utf8)
        let model = FilesModel(root: root, source: LocalFileSource())
        await model.start()
        await model.refreshOutline()
        XCTAssertNil(model.outline)
        await model.open(root + "/a.rs")
        await model.refreshOutline()
        XCTAssertEqual(model.outline?.map(\.name), ["a", "b"])
        await model.goto(definition: true)
        XCTAssertEqual(model.gotoNote, "m8.goto.selectWord")
        model.selectedText = { "a b" }
        await model.goto(definition: true)
        XCTAssertEqual(model.gotoNote, "m8.goto.selectWord")
        model.selectedText = { " b\n" }
        await model.goto(definition: true)
        XCTAssertNil(model.gotoNote)
        XCTAssertEqual(model.navTab, .search)
        XCTAssertEqual(model.finder.text, CodeOutline.declarationQuery("b"))
        await model.open(root + "/ghi chú.txt")
        XCTAssertNil(model.gotoNote)
    }
}

@MainActor
final class CompareAndPreviewTests: XCTestCase {
    func testTextCompare() async {
        let m = TextCompareModel()
        m.left = "a\nb"
        m.right = "a\r\nb"
        await m.run()
        XCTAssertEqual(m.state, .identical)
        m.right = "a\nc"
        XCTAssertEqual(m.state, .idle)
        await m.run()
        guard case .differs(let diff) = m.state else { return XCTFail("\(m.state)") }
        XCTAssertTrue(diff.lines.contains { $0.kind == .added && $0.text == "c" })
        m.left = String(repeating: "a", count: TextCompareModel.maxBytes + 1)
        await m.run()
        XCTAssertEqual(m.state, .tooLarge(.left))
        m.left = "a"
        m.right = String(repeating: "\n", count: TextCompareModel.maxLines + 1)
        await m.run()
        XCTAssertEqual(m.state, .tooLarge(.right))
    }

    func testTextCompareDropsAResultForTextThatChanged() async {
        let m = TextCompareModel()
        m.left = (0..<4000).map { "l\($0)" }.joined(separator: "\n")
        m.right = m.left + "\nz"
        let running = Task { await m.run() }
        await until { m.state != .idle }
        m.right = "other"
        await running.value
        XCTAssertEqual(m.state, .idle)
    }

    func testJsonTree() throws {
        guard case .json(let rows, false) = DocPreview.build(.json, #"{"b": [1, true, null], "a": {"tên": "x y"}, "e": {}}"#) else { return XCTFail() }
        XCTAssertEqual(rows.map(\.key), [nil, "b", "0", "1", "2", "a", "tên", "e"])
        XCTAssertEqual(rows.map(\.size), [3, 3, nil, nil, nil, 1, nil, 0])
        XCTAssertEqual(JSONTree.visible(rows, collapsed: [1]).map(\.key), [nil, "b", "a", "tên", "e"])
        XCTAssertEqual(JSONTree.visible(rows, collapsed: [0]).count, 1)
        for bad in ["{", "[1,]", "{\"a\" 1}", "nope", "1 2", "", String(repeating: "[", count: 200)] {
            guard case .invalid = DocPreview.build(.json, bad) else { return XCTFail(bad) }
        }
        let many = "[" + Array(repeating: "1", count: JSONTree.maxRows + 10).joined(separator: ",") + "]"
        guard case .json(let capped, true) = DocPreview.build(.json, many) else { return XCTFail() }
        XCTAssertEqual(capped.count, JSONTree.maxRows)
        guard case .tooLarge = DocPreview.build(.json, String(repeating: " ", count: DocPreview.maxBytes + 1)) else { return XCTFail() }
    }

    func testPreviewOpensOnlyWebLinks() {
        XCTAssertTrue(DocPreview.allows(URL(string: "https://example.com")!))
        XCTAssertTrue(DocPreview.allows(URL(string: "HTTP://example.com")!))
        for bad in ["file:///etc/passwd", "javascript:alert(1)", "data:text/html,x", "orrery://x", "relative/page.md"] {
            XCTAssertFalse(DocPreview.allows(URL(string: bad)!), bad)
        }
    }
}
