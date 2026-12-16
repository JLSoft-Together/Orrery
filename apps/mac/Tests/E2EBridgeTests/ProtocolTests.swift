import XCTest
@testable import E2EBridge
import OrreryBridge

final class ProtocolTests: XCTestCase {
    func testErrorCodesMatchSpecNames() {
        XCTAssertEqual(E2ECode.allCases.map(\.rawValue).sorted(), ["ambiguous", "bad_args", "disabled", "forbidden", "not_found", "offscreen", "timeout", "unsupported"])
    }

    func testReplyShapes() throws {
        let ok = try XCTUnwrap(E2EJSON.parse(E2EJSON.ok(.obj(["a": .number(1)]))))
        XCTAssertEqual(ok["ok"]?.bool, true)
        XCTAssertEqual(ok["result"]?["a"]?.number, 1)
        let bad = try XCTUnwrap(E2EJSON.parse(E2EJSON.fail(E2EFailure(.timeout, "slow", timeoutMs: 9))))
        XCTAssertEqual(bad["ok"]?.bool, false)
        XCTAssertEqual(bad["error"]?["code"]?.string, "timeout")
        XCTAssertEqual(bad["error"]?["timeoutMs"]?.int, 9)
    }

    func testNodeJsonUsesSpecFields() throws {
        let j = node("a", "button", label: "L", value: "V", at: box(1, 2, 3, 4)).json
        XCTAssertEqual(Set(j.object?.keys.map { $0 } ?? []), ["id", "role", "label", "value", "bounds", "enabled", "focused", "visible", "children"])
        XCTAssertEqual(j["bounds"]?["w"]?.number, 3)
    }

    func testBoundsGeometry() {
        XCTAssertTrue(box(0, 0, 100, 100).contains(box(10, 10, 5, 5)))
        XCTAssertFalse(box(0, 0, 100, 100).contains(box(98, 10, 5, 5)))
        XCTAssertTrue(box(0, 0, 10, 10).intersects(box(5, 5, 10, 10)))
        XCTAssertFalse(box(0, 0, 10, 10).intersects(box(10, 0, 10, 10)))
        XCTAssertEqual(box(0, 0, 10, 20).center.y, 10)
    }

    func testEnvParsing() throws {
        let tok = "0123456789abcdef"
        XCTAssertNil(E2EEnv.parse { _ in nil })
        XCTAssertNil(E2EEnv.parse { $0 == "ORRERY_E2E_TOKEN" ? "short" : nil })
        let vars = ["ORRERY_E2E_TOKEN": tok, "ORRERY_E2E_PORT": "4417", "ORRERY_E2E_ALLOW_OS_INPUT": "1", "ORRERY_E2E_OUT": "/o"]
        let e = try XCTUnwrap(E2EEnv.parse { vars[$0] })
        XCTAssertEqual(e.port, 4417)
        XCTAssertTrue(e.allowOsInput)
        XCTAssertFalse(e.allowAgentInput)
        XCTAssertEqual(e.outDir.path, "/o")
        let def = try XCTUnwrap(E2EEnv.parse { $0 == "ORRERY_E2E_TOKEN" ? tok : nil })
        XCTAssertEqual(def.port, 0)
        XCTAssertTrue(def.outDir.path.hasSuffix("orrery-e2e-out"))
    }

    func testInfoFileIsAtomicAndReplaced() throws {
        let d = FileManager.default.temporaryDirectory.appendingPathComponent("e2e-info-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: d, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: d) }
        try E2EEnv.writeInfo(dir: d, port: 5555, pid: 42)
        try E2EEnv.writeInfo(dir: d, port: 5556, pid: 43)
        let v = try XCTUnwrap(E2EJSON.parse(String(contentsOf: d.appendingPathComponent("e2e.json"), encoding: .utf8)))
        XCTAssertEqual(v["port"]?.int, 5556)
        XCTAssertEqual(v["pid"]?.int, 43)
        XCTAssertFalse(FileManager.default.fileExists(atPath: d.appendingPathComponent("e2e.json.tmp").path))
    }

    func testSafeScreenshotNames() async {
        await MainActor.run {
            XCTAssertEqual(E2ECapture.safeName("a/b c"), "a_b_c")
            XCTAssertEqual(E2ECapture.safeName("../x"), "_x")
            XCTAssertEqual(E2ECapture.safeName(""), "shot")
            XCTAssertEqual(E2ECapture.safeName("fail-rail.filter_1"), "fail-rail.filter_1")
        }
    }
}
