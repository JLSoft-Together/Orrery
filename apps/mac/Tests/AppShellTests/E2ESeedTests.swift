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
            _ = try E2ESeed.run(fixture: "monitor", args: .obj([:]), app: nil)
            XCTFail("expected failure")
        } catch {
            XCTAssertEqual(error.code, .unsupported)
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
