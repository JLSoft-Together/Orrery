import XCTest
@testable import FeatureAgentTools

final class PlanTests: XCTestCase {
    let doc = """
    # Plan
    - [ ] first
      - [x] nested done
      - [~] partial
    * [X] upper
    1. [ ] numbered
    - [ ]
    -[ ] nospace
    ```
    - [ ] in fence
    ```
    - [ ] after fence
    """

    func testParse() {
        let items = PlanParse.parseItems(doc)
        XCTAssertEqual(items.map(\.text), ["first", "nested done", "partial", "upper", "numbered", "after fence"])
        XCTAssertEqual(items.map(\.state), [.todo, .done, .partial, .done, .todo, .todo])
        XCTAssertEqual(items.map(\.depth), [0, 1, 1, 0, 0, 0])
        XCTAssertEqual(items[0].line, 2)
        XCTAssertEqual(PlanParse.counts(items).done, 2)
    }

    func testToggleChangesOnlyThatLine() throws {
        let items = PlanParse.parseItems(doc)
        let out = try PlanParse.toggleItem(doc, items[0])
        let before = doc.components(separatedBy: "\n")
        let after = out.components(separatedBy: "\n")
        XCTAssertEqual(after[1], "- [x] first")
        for i in before.indices where i != 1 { XCTAssertEqual(before[i], after[i]) }
        let back = try PlanParse.toggleItem(out, PlanParse.parseItems(out)[0])
        XCTAssertEqual(back, doc)
    }

    func testToggleStaleWhenTextChanged() {
        let item = PlanParse.parseItems(doc)[0]
        XCTAssertThrowsError(try PlanParse.toggleItem(doc.replacingOccurrences(of: "first", with: "other"), item)) { XCTAssertEqual($0 as? PlanError, .stale) }
        XCTAssertThrowsError(try PlanParse.toggleLine(doc, line: 99, expectChecked: false))
    }

    func testCRLFPreserved() throws {
        let text = "- [ ] a\r\n- [ ] b\r\n"
        let out = try PlanParse.toggleItem(text, PlanParse.parseItems(text)[1])
        XCTAssertEqual(out, "- [ ] a\r\n- [x] b\r\n")
    }

    func testPlanFileNames() {
        XCTAssertTrue(PlanParse.isPlanFile("PLAN-x.md"))
        XCTAssertTrue(PlanParse.isPlanFile("progress-a.MD"))
        XCTAssertFalse(PlanParse.isPlanFile("README.md"))
        XCTAssertFalse(PlanParse.isPlanFile("plan-.md"))
        XCTAssertFalse(PlanParse.isPlanFile("plan-x.txt"))
    }

    func testSortByMtimeThenName() {
        let f = { (n: String, m: Int64) in PlanFile(path: n, name: n, mtimeMs: m, items: []) }
        XCTAssertEqual(PlanParse.sorted([f("b", 1), f("a", 1), f("c", 5)]).map(\.name), ["c", "a", "b"])
    }

    private func tempRoot() throws -> String {
        let dir = NSTemporaryDirectory() + "plan-\(UUID().uuidString)"
        try FileManager.default.createDirectory(atPath: dir + "/.planning", withIntermediateDirectories: true)
        return dir
    }

    func testScanAndWriteToggle() throws {
        let root = try tempRoot()
        defer { try? FileManager.default.removeItem(atPath: root) }
        try "- [ ] a\n- [x] b\n".write(toFile: root + "/.planning/PLAN-one.md", atomically: true, encoding: .utf8)
        try "- [ ] c\n".write(toFile: root + "/TODO-two.md", atomically: true, encoding: .utf8)
        try "- [ ] z\n".write(toFile: root + "/notes.md", atomically: true, encoding: .utf8)
        let files = PlanScan.scan(root: root)
        XCTAssertEqual(Set(files.map(\.name)), ["PLAN-one.md", "TODO-two.md"])
        let one = try XCTUnwrap(files.first { $0.name == "PLAN-one.md" })
        guard case .success(let fresh) = PlanScan.writeToggle(one, item: one.items[0]) else { return XCTFail("toggle failed") }
        XCTAssertEqual(fresh.items[0].state, .done)
        XCTAssertEqual(try String(contentsOfFile: one.path, encoding: .utf8), "- [x] a\n- [x] b\n")
    }

    func testWriteRefusedWhenFileChanged() throws {
        let root = try tempRoot()
        defer { try? FileManager.default.removeItem(atPath: root) }
        let path = root + "/PLAN-x.md"
        try "- [ ] a\n".write(toFile: path, atomically: true, encoding: .utf8)
        let file = try XCTUnwrap(PlanScan.scan(root: root).first)
        try FileManager.default.setAttributes([.modificationDate: Date().addingTimeInterval(60)], ofItemAtPath: path)
        guard case .failure(let e) = PlanScan.writeToggle(file, item: file.items[0]) else { return XCTFail("expected failure") }
        XCTAssertEqual(e, .stale)
        XCTAssertEqual(try String(contentsOfFile: path, encoding: .utf8), "- [ ] a\n")
    }

    @MainActor func testModelLoadsAndToggles() async throws {
        let root = try tempRoot()
        defer { try? FileManager.default.removeItem(atPath: root) }
        try "- [ ] a\n".write(toFile: root + "/SPEC-x.md", atomically: true, encoding: .utf8)
        let model = PlanBoardModel(root: root)
        await model.reload()
        XCTAssertEqual(model.phase, .ready)
        let file = try XCTUnwrap(model.files.first)
        await model.toggle(file, file.items[0])
        XCTAssertNil(model.error)
        XCTAssertEqual(model.totals.done, 1)
        model.toggleFold(file)
        XCTAssertTrue(model.isFolded(file))
    }
}
