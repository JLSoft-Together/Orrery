#if ORRERY_E2E
import XCTest
@testable import AppShell
import E2EBridge
import OrreryBridge

@MainActor
final class E2ESeedTests: XCTestCase {
    func testPaneCountDefaultsToOneAndAddsTheExtraPane() throws {
        XCTAssertEqual(try E2ESeed.count(.obj([:])), 1)
        XCTAssertEqual(try E2ESeed.count(.obj(["panes": .number(3)])), 3)
        XCTAssertEqual(try E2ESeed.count(.obj(["panes": .number(3), "addPane": .bool(true)])), 4)
        XCTAssertEqual(try E2ESeed.count(.obj(["addPane": .bool(true)])), 1)
    }

    func testPaneCountHasAMax() {
        XCTAssertThrowsError(try E2ESeed.count(.obj(["panes": .number(16), "addPane": .bool(true)])))
    }

    func testUnknownFixtureIsUnsupported() {
        do throws(E2EFailure) {
            _ = try E2ESeed.run(fixture: "nope", args: .obj([:]), app: nil)
            XCTFail("expected failure")
        } catch {
            XCTAssertEqual(error.code, .unsupported)
        }
    }

    private func sandbox() throws -> [String: String] {
        let base = FileManager.default.temporaryDirectory.appendingPathComponent("e2e-seed-\(UUID().uuidString)")
        addTeardownBlock { try? FileManager.default.removeItem(at: base) }
        let data = base.appendingPathComponent("data")
        try FileManager.default.createDirectory(at: data, withIntermediateDirectories: true)
        try Data("x".utf8).write(to: data.appendingPathComponent(".orrery-e2e-sandbox"))
        return ["CCM_DATA_DIR": data.path, "CLAUDE_CONFIG_DIR": base.appendingPathComponent("claude").path]
    }

    func testMonitorSeedWritesThreeSessionsInsideTheSandbox() throws {
        let env = try sandbox()
        var next = 500
        let out = try E2EMonitorSeed.run(env: env) {
            next += 1
            return next
        }
        XCTAssertEqual(out["sessions"]?.int, 3)
        let dir = URL(fileURLWithPath: env["CLAUDE_CONFIG_DIR"]!).appendingPathComponent("sessions")
        XCTAssertEqual(try FileManager.default.contentsOfDirectory(atPath: dir.path).sorted(), ["501.json", "502.json", "503.json"])
    }

    func testMonitorSeedRefusesDirsOutsideTheSandbox() throws {
        var outside = try sandbox()
        outside["CLAUDE_CONFIG_DIR"] = FileManager.default.temporaryDirectory.appendingPathComponent("elsewhere/claude").path
        var unmarked = try sandbox()
        try FileManager.default.removeItem(atPath: unmarked["CCM_DATA_DIR"]! + "/.orrery-e2e-sandbox")
        for env in [outside, unmarked, [:]] {
            do throws(E2EFailure) {
                _ = try E2EMonitorSeed.run(env: env)
                XCTFail("expected failure")
            } catch {
                XCTAssertEqual(error.code, .forbidden)
            }
        }
    }

    func testOpenLinkUsesTheAppleEventHandlerPath() throws {
        let links = LinkIntake()
        var delivered: [String] = []
        links.attach { delivered.append($0); return true }
        _ = try E2ESeed.openLink("agent-monitor://focus?k=abc", links: links)
        XCTAssertEqual(delivered, ["agent-monitor://focus?k=abc"])
    }

    func testOpenLinkRefusesUnroutableLinks() {
        let links = LinkIntake()
        do throws(E2EFailure) {
            _ = try E2ESeed.openLink("agent-monitor://unknown", links: links)
            XCTFail("expected failure")
        } catch {
            XCTAssertEqual(error.code, .badArgs)
        }
    }
}
#endif
