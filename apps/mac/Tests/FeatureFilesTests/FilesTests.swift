import XCTest
import OrreryBridge
@testable import FeatureFiles

actor CountingFiles: FileSource {
    var lists: [String] = []
    let content: FileReadResult

    init(content: FileReadResult = .text("alpha\nBeta fold\nfold fold\r\nend")) {
        self.content = content
    }

    func list(_ dir: String) async throws -> [FileEntry] {
        lists.append(dir)
        if dir.hasSuffix("/src") { return [FileEntry(name: "main.rs", path: dir + "/main.rs", isDirectory: false)] }
        return [FileEntry(name: "src", path: dir + "/src", isDirectory: true), FileEntry(name: "a.txt", path: dir + "/a.txt", isDirectory: false)]
    }

    func read(_ path: String, limit: Int) async throws -> FileReadResult { content }
}

@MainActor
final class FilesTests: XCTestCase {
    func testTreeRowsLazyLoadOnExpand() async {
        let src = CountingFiles()
        let m = FilesModel(root: "/r", source: src)
        await m.start()
        await m.start()
        XCTAssertEqual(m.rows.map(\.entry.name), ["src", "a.txt"])
        var lists = await src.lists
        XCTAssertEqual(lists, ["/r"])
        await m.toggle("/r/src")
        XCTAssertEqual(m.rows.map(\.entry.name), ["src", "main.rs", "a.txt"])
        XCTAssertEqual(m.rows[1].depth, 1)
        await m.toggle("/r/src")
        await m.toggle("/r/src")
        lists = await src.lists
        XCTAssertEqual(lists, ["/r", "/r/src"])
        XCTAssertEqual(m.tree.relative("/r/src/main.rs"), "src/main.rs")
    }

    func testOpenAndSearch() async throws {
        let m = FilesModel(root: "/r", source: CountingFiles())
        await m.open("/r/a.txt")
        XCTAssertEqual(m.viewer, .text)
        XCTAssertEqual(m.lines.count, 4)
        XCTAssertEqual(m.lines[2].text, "fold fold")
        m.query = "FOLD"
        for _ in 0..<50 where m.matches.isEmpty { try await Task.sleep(for: .milliseconds(10)) }
        XCTAssertEqual(m.matches.count, 3)
        XCTAssertEqual(m.current?.line, 1)
        XCTAssertEqual(m.lines[2].marks, [0..<4, 5..<9])
        XCTAssertTrue(m.handle(.submit))
        XCTAssertEqual(m.cursor, 1)
        XCTAssertTrue(m.handle(.up))
        XCTAssertTrue(m.handle(.up))
        XCTAssertEqual(m.cursor, 2)
        XCTAssertEqual(m.status, "3 / 3")
        XCTAssertTrue(m.handle(.cancel))
        XCTAssertEqual(m.query, "")
    }

    func testBinaryAndLarge() async {
        let b = FilesModel(root: "/r", source: CountingFiles(content: .binary(10)))
        await b.open("/r/x")
        XCTAssertEqual(b.viewer, .binary(10))
        XCTAssertEqual(FileSort.classify(Data([65, 0, 66]), size: 3, limit: 10), .binary(3))
        XCTAssertEqual(FileSort.classify(Data("hi".utf8), size: 2, limit: 10), .text("hi"))
        XCTAssertEqual(FileSort.classify(Data(), size: 20, limit: 10), .tooLarge(20))
    }

    func testSearchCapsAndSortsEntries() {
        let lines = Array(repeating: "aaaa", count: 2000)
        XCTAssertEqual(TextSearch.find("a", in: lines).count, TextSearch.maxMatches)
        XCTAssertEqual(TextSearch.find("", in: lines), [])
        let sorted = FileSort.sorted([
            FileEntry(name: "b.txt", path: "b", isDirectory: false), FileEntry(name: ".git", path: ".git", isDirectory: true),
            FileEntry(name: "Z", path: "Z", isDirectory: true), FileEntry(name: "a10", path: "a10", isDirectory: false),
            FileEntry(name: "a2", path: "a2", isDirectory: false),
        ])
        XCTAssertEqual(sorted.map(\.name), ["Z", "a2", "a10", "b.txt"])
    }

    func testLocalFileSourceReadsRealDirectory() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-files-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir.appendingPathComponent("sub"), withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        try "x\ny".write(to: dir.appendingPathComponent("f.txt"), atomically: true, encoding: .utf8)
        let src = LocalFileSource()
        let list = try await src.list(dir.path)
        XCTAssertEqual(list.map(\.name), ["sub", "f.txt"])
        let r = try await src.read(dir.appendingPathComponent("f.txt").path, limit: 100)
        XCTAssertEqual(r, .text("x\ny"))
        let big = try await src.read(dir.appendingPathComponent("f.txt").path, limit: 1)
        XCTAssertEqual(big, .tooLarge(3))
    }
}
